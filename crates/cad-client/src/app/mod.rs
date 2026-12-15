pub(crate) mod context;
pub(crate) mod platform;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::IsTerminal;
use std::process::ExitCode;

use clap::{ArgMatches, FromArgMatches};

use self::context::CommandContext;
use self::platform::Platform;
use crate::cli::args::LocalInputPath;
use crate::cli::{Cli, CompanyArg, OutputFormat, command_with_help_header};
use crate::cmds::Invocation;
use crate::config::{
    AppConfig, Environment, ProcessEnvironment, load_profiles, picking_without_company,
};
use crate::error::CliError;
use crate::exec::update::notice::{self, BackgroundCheck};
use crate::support::credentials::CredentialStore;
use crate::support::operable::operable_companies;
use crate::support::pick::{self, Picking};
use crate::support::profiles::{ProfileSet, ProfileStore};
use crate::support::terminal::{ProcessTerminal, StatusKind, Terminal};

/// Parses the supplied process arguments and executes the application.
pub async fn run<I, T>(args: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    // A shell asking for candidates is answered before anything else runs.
    if let Some(code) = crate::completion::try_complete(&args) {
        return code;
    }
    let parsed = command_with_help_header()
        .try_get_matches_from(args)
        .and_then(|matches| Cli::from_arg_matches(&matches).map(|cli| (cli, matches)));
    let (cli, matches) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => {
            let code = error.exit_code();
            let _ = error.print();
            return u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from);
        }
    };

    let terminal = ProcessTerminal;
    let environment = ProcessEnvironment;
    // Started before the command so it runs alongside it; read afterwards only
    // if it has already finished.
    let update_check = (cli.command.checks_for_updates()
        && notice::enabled(
            &environment,
            cli.global.output,
            std::io::stderr().is_terminal(),
        ))
    .then(|| BackgroundCheck::start(&environment))
    .flatten();

    let output = cli.global.output;
    let store = CredentialStore::from_environment(&environment);
    let profiles = ProfileStore::from_environment(&environment);
    let code = match execute(cli, &matches, &environment, &store, &profiles, &terminal).await {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            report_error(&terminal, &error, output);
            error.exit_code()
        }
    };

    if let Some(check) = update_check
        && let Some(message) = check.finish().await
    {
        let _ = terminal.status(StatusKind::Info, &message);
    }
    code
}

/// Tells the caller why the command failed: a status line for a person, one
/// JSON object for a program.
fn report_error(terminal: &dyn Terminal, error: &CliError, output: OutputFormat) {
    let _ = match output {
        OutputFormat::Table => terminal.status(StatusKind::Error, &error.to_string()),
        OutputFormat::Json | OutputFormat::Jsonl => {
            crate::output::write_error(error, &mut std::io::stderr().lock())
        }
    };
}

/// Runs the parsed command and returns the process exit status.
async fn execute(
    cli: Cli,
    matches: &ArgMatches,
    environment: &impl Environment,
    store: &CredentialStore,
    profiles: &ProfileStore,
    terminal: &dyn Terminal,
) -> Result<u8, CliError> {
    let output = cli.global.output;
    let command_context = CommandContext::new(terminal, cli.global.yes);
    // Artefacts generated from the command definition need no server and no
    // credentials, so they are dispatched before configuration is even resolved.
    let online = match cli.command.into_invocation() {
        Invocation::Offline(command) => return command.run(terminal).map(|()| 0),
        Invocation::Standalone(command) => {
            let report = command
                .run(&command_context, environment, cli.global.request_timeout)
                .await?;
            terminal.write_output(&report.value, output)?;
            terminal.status(report.status, &report.summary)?;
            // Reading matter is for the table view; a caller asking for JSON
            // is a program and gets the data alone.
            if output == OutputFormat::Table
                && let Some(notes) = &report.notes
            {
                terminal.notes(&notes.heading, &notes.body)?;
            }
            return Ok(report.exit_status);
        }
        Invocation::Use(group) => {
            let report = group
                .run(&command_context, &cli.global, environment, store, profiles)
                .await?;
            terminal.write_output(&report.value, output)?;
            for (kind, message) in &report.messages {
                terminal.status(*kind, message)?;
            }
            return Ok(0);
        }
        Invocation::Online(online) => online,
    };

    let (set, ignored) = load_profiles(&cli.global, environment, profiles)?;
    if let Some(error) = ignored {
        terminal.status(
            StatusKind::Warning,
            &format!("ignoring profiles: {}", error.message()),
        )?;
    }
    let picking = cli.global.company_id == Some(CompanyArg::Pick);
    if picking {
        // `--company-id -` is for a command that acts on a company, and for a
        // person who can answer the list.
        if !online.needs_company() {
            return Err(picking_without_company());
        }
        pick::require_terminal(terminal, Picking::CompanyFlag)?;
    }
    let config = if picking {
        AppConfig::resolve_unscoped(&cli.global, environment, store, &set)?
    } else {
        AppConfig::resolve(&cli.global, environment, store, &set)?
    };
    // Refused before any request: the platform's own choice of company for
    // the key is never used.
    if online.needs_company() && !picking {
        config.require_company()?;
    }
    // Local preconditions are checked before the identity request so a typo
    // in a path does not cost a network round-trip to fail on.
    check_local_inputs(matches)?;
    let platform = if picking {
        connect_picking(config, &set, &command_context).await?
    } else {
        Platform::connect(config).await?
    };

    let status_tree = online.is_status_tree();
    let result = online.run(&command_context, &platform).await?;

    // Data first, confirmation second: stdout stays pure, and the reader sees
    // that the command finished rather than guessing from an empty result.
    if status_tree && output == OutputFormat::Table {
        let mut rows = crate::cmds::status::tree_table_rows(&result)?;
        let company_id = platform.scoped()?.company_id();
        let company_name = platform
            .connected()
            .companies()
            .list()
            .await
            .ok()
            .and_then(|companies| {
                companies
                    .into_iter()
                    .find(|company| company.id == company_id)
            })
            .and_then(|company| crate::support::profiles::company_label(&company))
            .unwrap_or_else(|| company_id.to_string());
        let heading = format!("Status {company_name}");
        if let Some(items) = rows.as_array_mut() {
            for row in items {
                if let Some(object) = row.as_object_mut()
                    && let Some(value) = object.remove("hierarchy")
                {
                    object.insert(heading.clone(), value);
                }
            }
        }
        terminal.write_ordered_table(
            &rows,
            &[&heading, "description", "OK?", "warnings (API value)"],
        )?;
    } else {
        terminal.write_output(&result, output)?;
    }
    let (kind, summary) = completion_summary(&result);
    terminal.status(kind, &summary)?;
    Ok(0)
}

/// Connects without a company, asks which of the companies the login can act
/// on to use for this one command, and scopes the session to it. Nothing is
/// saved.
async fn connect_picking(
    config: AppConfig,
    profiles: &ProfileSet,
    context: &CommandContext<'_>,
) -> Result<Platform, CliError> {
    let current = config
        .profile()
        .and_then(|name| profiles.get(name))
        .and_then(|profile| profile.company.as_ref())
        .map(|company| company.id);
    let platform = context
        .during(
            "checking the API key with the server",
            Platform::connect(config),
        )
        .await?;
    let operable = context
        .during(
            "listing the companies",
            operable_companies(platform.connected()),
        )
        .await?;
    if operable.is_empty() {
        return Err(CliError::Input(
            "your login cannot pick a company; it can act on no company".to_owned(),
        ));
    }
    let company = pick::company(context.terminal(), &operable, current)?;
    context
        .during(
            "checking access to the company",
            platform.for_company(company.id),
        )
        .await
}

/// Short confirmation written to stderr once the data has been emitted.
///
/// An empty collection is reported as a warning rather than a success: nothing
/// went wrong, but an empty answer is far more often a filter that missed than
/// a result the caller expected.
fn completion_summary(value: &serde_json::Value) -> (StatusKind, String) {
    match value {
        serde_json::Value::Array(items) if items.is_empty() => {
            (StatusKind::Warning, "no results".to_owned())
        }
        serde_json::Value::Array(items) if items.len() == 1 => {
            (StatusKind::Success, "1 result".to_owned())
        }
        serde_json::Value::Array(items) => {
            (StatusKind::Success, format!("{} results", items.len()))
        }
        serde_json::Value::Null => (StatusKind::Success, "done".to_owned()),
        _ => (StatusKind::Success, "1 result".to_owned()),
    }
}

/// Verifies that every local path the invocation names can actually be opened.
///
/// The selection is by *type*: every argument whose value is a
/// [`LocalInputPath`] is checked, whatever it is called and whichever command
/// declares it. A mismatched argument simply fails the downcast, so this walk
/// never depends on a list of argument names being kept in sync.
fn check_local_inputs(matches: &ArgMatches) -> Result<(), CliError> {
    let mut current = matches;
    loop {
        for id in current.ids() {
            if let Ok(Some(path)) = current.try_get_one::<LocalInputPath>(id.as_str()) {
                check_readable(path)?;
            }
        }
        match current.subcommand() {
            Some((_, sub)) => current = sub,
            None => return Ok(()),
        }
    }
}

fn check_readable(path: &LocalInputPath) -> Result<(), CliError> {
    if path.is_stdin() {
        return Ok(());
    }
    std::fs::File::open(path.as_path())
        .map(drop)
        .map_err(|error| {
            CliError::Input(format!("cannot read {}: {error}", path.as_path().display()))
        })
}
