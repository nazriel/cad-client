//! End-to-end coverage of the bootstrap: real argument parsing, real config
//! resolution, a real `cad-api` client and a loopback HTTP fixture. Only the
//! process terminal and the process environment are substituted.
//!
//! These stay beside the code because they drive the private `execute()` seam
//! with fakes. Black-box coverage of the shipped binary lives in `tests/cli.rs`.

use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::Mutex;

use clap::CommandFactory;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{Cli, FromArgMatches, check_local_inputs, execute};
use crate::cli::OutputFormat;
use crate::config::Environment;
use crate::error::CliError;
use crate::output::TableStyle;
use crate::support::credentials::memory::empty_store;
use crate::support::profiles::{Profile, ProfileName, ProfileSet, ProfileStore};
use crate::support::terminal::{Progress, StatusKind, Terminal, Validator};

const COMPANY_ID: Uuid = Uuid::from_u128(0x0000_0000_0000_0000_0000_0000_0000_0042);
const IDENTITY_PATH: &str = "/api/auth/v2/machine/identity";
const COMPANIES_PATH: &str = "/api/accounts/v1/companies";
const COMPANY_TEMPLATES_PATH: &str = "/api/accounts/v1/template-companies";
const BENCHMARKS_PATH: &str = "/api/benchmarks/v2/benchmarks";
const BENCHMARKS_UPDATE_PATH: &str = "/api/benchmarks/v1/benchmarks";
const ACTIVITY_CATEGORIES_PATH: &str = "/api/activities/v1/activity-categories";
const ACTIVITY_GROUPS_PATH: &str = "/api/activities/v1/activity-groups";
const REPORTING_PERIODS_PATH: &str = "/api/reporting-periods/v1/reporting-periods";
const ORGANIZATIONAL_UNITS_PATH: &str = "/api/organizational-units/v1/organizational-units";

#[derive(Default)]
struct FakeEnvironment(HashMap<String, String>);

impl Environment for FakeEnvironment {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
}

fn credentials() -> FakeEnvironment {
    FakeEnvironment(HashMap::from([
        ("CAD_API_KEY".into(), Uuid::nil().to_string()),
        ("CAD_API_SECRET".into(), "secret".into()),
        // A command that acts on a company is refused without one.
        ("CAD_COMPANY_ID".into(), COMPANY_ID.to_string()),
    ]))
}

#[derive(Default)]
struct FakeTerminal {
    stdout: Mutex<Vec<u8>>,
    status: Mutex<Vec<(StatusKind, String)>>,
    /// Headings of the notes blocks written.
    notes: Mutex<Vec<String>>,
    progress: Mutex<Vec<String>>,
    confirmations: Mutex<Vec<String>>,
    interactive: bool,
    /// The indexes a person picks in `select`, in order.
    picks: Mutex<VecDeque<usize>>,
    /// What `select` showed: the label, the options, and where the cursor was.
    menus: Mutex<Vec<(String, Vec<String>, usize)>>,
}

impl FakeTerminal {
    fn stdout(&self) -> String {
        String::from_utf8(self.stdout.lock().expect("stdout lock").clone())
            .expect("stdout is UTF-8")
    }

    fn statuses(&self) -> Vec<(StatusKind, String)> {
        self.status.lock().expect("status lock").clone()
    }

    fn confirmations(&self) -> Vec<String> {
        self.confirmations
            .lock()
            .expect("confirmation lock")
            .clone()
    }

    /// A terminal whose person picks `indexes` from the lists, in order.
    fn picking(indexes: &[usize]) -> Self {
        Self {
            interactive: true,
            picks: Mutex::new(indexes.iter().copied().collect()),
            ..Self::default()
        }
    }

    fn menus(&self) -> Vec<(String, Vec<String>, usize)> {
        self.menus.lock().expect("menus lock").clone()
    }
}

/// Records that an operation announced itself; there is nothing to draw.
struct RecordedProgress;

impl Progress for RecordedProgress {}

impl Terminal for FakeTerminal {
    fn status(&self, kind: StatusKind, message: &str) -> Result<(), CliError> {
        self.status
            .lock()
            .expect("status lock")
            .push((kind, message.to_owned()));
        Ok(())
    }

    fn notes(&self, heading: &str, _body: &str) -> Result<(), CliError> {
        self.notes
            .lock()
            .expect("notes lock")
            .push(heading.to_owned());
        Ok(())
    }

    fn confirm(&self, prompt: &str, assume_yes: bool) -> Result<(), CliError> {
        self.confirmations
            .lock()
            .expect("confirmation lock")
            .push(prompt.to_owned());
        if assume_yes {
            return Ok(());
        }
        if self.interactive {
            return Ok(());
        }
        Err(CliError::Input(
            "operations that require confirmation outside a TTY require --yes".to_owned(),
        ))
    }

    fn read_stdin(&self) -> Result<Vec<u8>, CliError> {
        Ok(Vec::new())
    }

    fn is_interactive(&self) -> bool {
        self.interactive
    }

    fn prompt(&self, _label: &str, _validate: Validator) -> Result<String, CliError> {
        Err(CliError::Input(
            "this fake terminal answers no prompts".to_owned(),
        ))
    }

    fn prompt_secret(
        &self,
        _label: &str,
        _validate: Validator,
    ) -> Result<secrecy::SecretString, CliError> {
        Err(CliError::Input(
            "this fake terminal answers no prompts".to_owned(),
        ))
    }

    fn select(&self, label: &str, options: &[String], start: usize) -> Result<usize, CliError> {
        self.menus
            .lock()
            .expect("menus lock")
            .push((label.to_owned(), options.to_vec(), start));
        self.picks
            .lock()
            .expect("picks lock")
            .pop_front()
            .ok_or_else(|| CliError::Input("this fake terminal answers no prompts".to_owned()))
    }

    fn ask(&self, _question: &str) -> Result<bool, CliError> {
        Ok(false)
    }

    fn open_url(&self, _url: &str) -> bool {
        false
    }

    fn write_output(
        &self,
        value: &serde_json::Value,
        format: OutputFormat,
    ) -> Result<(), CliError> {
        let mut stdout = self.stdout.lock().expect("stdout lock");
        crate::output::write_styled(value, format, &mut *stdout, TableStyle::PLAIN)
    }

    fn write_bytes(&self, bytes: &[u8]) -> Result<(), CliError> {
        self.stdout
            .lock()
            .expect("stdout lock")
            .extend_from_slice(bytes);
        Ok(())
    }

    fn progress(&self, message: &str) -> Box<dyn Progress> {
        self.progress
            .lock()
            .expect("progress lock")
            .push(message.to_owned());
        Box::new(RecordedProgress)
    }
}

/// A loopback fixture that answers the machine identity endpoint and nothing else.
async fn mock_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "principal": {
                "userId": Uuid::nil(),
                "affiliatedCompanyId": COMPANY_ID
            },
            "companySelection": {
                "resolvedCompanyId": COMPANY_ID,
                "source": "DEFAULT"
            }
        })))
        .mount(&server)
        .await;
    server
}

async fn request_paths(server: &MockServer) -> Vec<String> {
    server
        .received_requests()
        .await
        .expect("the mock server records requests")
        .iter()
        .map(|request| format!("{} {}", request.method, request.url.path()))
        .collect()
}

async fn run_cli(
    arguments: &[&str],
    environment: &FakeEnvironment,
    terminal: &FakeTerminal,
) -> Result<(), CliError> {
    run_cli_status(arguments, environment, terminal)
        .await
        .map(|status| assert_eq!(status, 0, "a platform command exits 0"))
}

/// Like [`run_cli`], for commands whose successful exit status varies.
async fn run_cli_status(
    arguments: &[&str],
    environment: &FakeEnvironment,
    terminal: &FakeTerminal,
) -> Result<u8, CliError> {
    let matches = Cli::command()
        .try_get_matches_from(arguments)
        .expect("arguments parse");
    let cli = Cli::from_arg_matches(&matches).expect("arguments map to Cli");
    execute(
        cli,
        &matches,
        environment,
        &empty_store(),
        &ProfileStore::new(None),
        terminal,
    )
    .await
}

#[test]
fn local_input_check_walks_nested_subcommands() {
    let matches = |arguments: &[&str]| {
        Cli::command()
            .try_get_matches_from(arguments)
            .expect("arguments parse")
    };

    let error = check_local_inputs(&matches(&[
        "cad-cli",
        "report",
        "create",
        "--input",
        "definitely-missing.json",
    ]))
    .expect_err("a missing input file must fail");
    assert!(error.to_string().contains("definitely-missing.json"));

    let error = check_local_inputs(&matches(&[
        "cad-cli",
        "document",
        "upload",
        "--file",
        "missing-evidence.pdf",
    ]))
    .expect_err("a missing upload source must fail");
    assert!(error.to_string().contains("missing-evidence.pdf"));

    check_local_inputs(&matches(&["cad-cli", "report", "create", "--input", "-"]))
        .expect("stdin is always readable");
    check_local_inputs(&matches(&["cad-cli", "company", "list"]))
        .expect("a command without inputs has nothing to check");
}

#[tokio::test]
async fn company_list_renders_the_server_payload_as_json() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": COMPANY_ID,
                "name": "Acme",
                "displayName": "Acme NV",
                "createdAt": "2026-01-01T00:00:00Z",
                "isConsultingCompany": false,
                "isDemoCompany": false,
                "availableClientCompanies": null,
                "companyStatus": "ACTIVE"
            }])),
        )
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "company",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("company list should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {COMPANIES_PATH}")
        ]
    );

    let rendered: serde_json::Value =
        serde_json::from_str(&terminal.stdout()).expect("stdout is JSON");
    assert_eq!(rendered[0]["displayName"], "Acme NV");

    // The confirmation belongs to stderr; stdout above is still pure JSON.
    assert_eq!(
        terminal.statuses(),
        [(StatusKind::Success, "1 result".to_owned())]
    );
}

#[tokio::test]
async fn company_create_confirms_the_invoice_impact_before_posting() {
    let server = mock_server().await;
    let template_id = Uuid::from_u128(0x43);
    Mock::given(method("POST"))
        .and(path(COMPANIES_PATH))
        .and(body_json(serde_json::json!({
            "name": "Acme GmbH",
            "template": "TEMPLATE_COMPANY",
            "companyTemplateId": template_id
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": COMPANY_ID,
            "name": "Acme GmbH",
            "displayName": "Acme GmbH",
            "createdAt": "2026-01-01T00:00:00Z",
            "isConsultingCompany": false,
            "isDemoCompany": false,
            "availableClientCompanies": null,
            "companyStatus": "ACTIVE"
        })))
        .mount(&server)
        .await;
    let mut input = tempfile::NamedTempFile::new().expect("temporary company input");
    writeln!(
        input,
        "{{\"name\":\"Acme GmbH\",\"template\":\"TEMPLATE_COMPANY\",\"companyTemplateId\":\"{template_id}\"}}"
    )
    .expect("write company input");
    let input_path = input.path().to_str().expect("UTF-8 input path");
    let terminal = FakeTerminal {
        interactive: true,
        ..Default::default()
    };

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "company",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("confirmed company creation should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("POST {COMPANIES_PATH}")
        ]
    );
    assert_eq!(
        terminal.confirmations(),
        ["Creating a company may affect your next invoice. Continue?"]
    );
    let rendered: serde_json::Value =
        serde_json::from_str(&terminal.stdout()).expect("stdout is JSON");
    assert_eq!(rendered["name"], "Acme GmbH");
}

#[tokio::test]
async fn company_create_outside_a_tty_requires_yes_before_posting() {
    let server = mock_server().await;
    let mut input = tempfile::NamedTempFile::new().expect("temporary company input");
    writeln!(input, "{{\"name\":\"Acme GmbH\"}}").expect("write company input");
    let input_path = input.path().to_str().expect("UTF-8 input path");
    let terminal = FakeTerminal::default();

    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "company",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("non-interactive company creation needs --yes");

    assert!(error.to_string().contains("require confirmation"));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")]
    );
}

#[tokio::test]
async fn company_create_with_yes_posts_without_an_interactive_terminal() {
    let server = mock_server().await;
    Mock::given(method("POST"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": COMPANY_ID,
            "name": "Acme GmbH",
            "displayName": "Acme GmbH",
            "createdAt": "2026-01-01T00:00:00Z",
            "isConsultingCompany": false,
            "isDemoCompany": false,
            "availableClientCompanies": null,
            "companyStatus": "ACTIVE"
        })))
        .mount(&server)
        .await;
    let mut input = tempfile::NamedTempFile::new().expect("temporary company input");
    writeln!(input, "{{\"name\":\"Acme GmbH\"}}").expect("write company input");
    let input_path = input.path().to_str().expect("UTF-8 input path");
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--yes",
            "company",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("--yes should permit non-interactive company creation");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("POST {COMPANIES_PATH}")
        ]
    );
}

#[tokio::test]
async fn company_template_list_renders_the_server_payload_as_json() {
    let server = mock_server().await;
    let template_id = Uuid::from_u128(0x43);
    Mock::given(method("GET"))
        .and(path(COMPANY_TEMPLATES_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": template_id,
                "name": "Consulting template",
                "displayName": "Consulting template",
                "createdAt": "2026-01-01T00:00:00Z",
                "isConsultingCompany": true,
                "isDemoCompany": false,
                "availableClientCompanies": null,
                "companyStatus": "ACTIVE",
                "templateDescription": "Prepared consulting configuration"
            }])),
        )
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "company-template",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("company template list should succeed");

    let rendered: serde_json::Value =
        serde_json::from_str(&terminal.stdout()).expect("stdout is JSON");
    assert_eq!(rendered[0]["id"], template_id.to_string());
}

#[tokio::test]
async fn benchmark_read_hides_the_singleton_collection_wrapper() {
    let server = mock_server().await;
    let benchmark_id = Uuid::from_u128(7);
    let reporting_period_id = Uuid::from_u128(8);
    let revenue_unit_id = Uuid::from_u128(9);
    Mock::given(method("GET"))
        .and(path(BENCHMARKS_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": benchmark_id,
                "reportingPeriodId": reporting_period_id,
                "fullTimeEmployees": 42.0,
                "grossAnnualRevenue": null,
                "grossAnnualRevenueUnitId": revenue_unit_id,
                "highLevelSectorCode": "C",
                "lowLevelSectorCode": null,
                "location": "DENMARK",
                "sectorGroup": "INDUSTRY"
            }])),
        )
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "benchmark",
            "read",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("benchmark read should succeed");

    let rendered: serde_json::Value =
        serde_json::from_str(&terminal.stdout()).expect("stdout is JSON");
    assert!(rendered.is_object(), "the CLI must not emit the API array");
    assert_eq!(rendered["id"], benchmark_id.to_string());
    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {BENCHMARKS_PATH}")
        ]
    );
    assert_eq!(
        terminal.statuses(),
        [(StatusKind::Success, "1 result".to_owned())]
    );
}

#[tokio::test]
async fn benchmark_create_initializes_then_updates_without_the_deprecated_read() {
    for status in [200, 201] {
        let server = mock_server().await;
        let id = Uuid::from_u128(7);
        let period = Uuid::from_u128(8);
        let unit = Uuid::from_u128(9);
        let benchmark = serde_json::json!({
            "id": id, "reportingPeriodId": period, "fullTimeEmployees": 42.0,
            "grossAnnualRevenue": null, "grossAnnualRevenueUnitId": unit,
            "highLevelSectorCode": "C", "lowLevelSectorCode": null,
            "location": "DENMARK", "sectorGroup": "INDUSTRY"
        });
        Mock::given(method("POST"))
            .and(path(BENCHMARKS_PATH))
            .respond_with(ResponseTemplate::new(status).set_body_json(&benchmark))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path(format!("{BENCHMARKS_UPDATE_PATH}/{id}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(&benchmark))
            .expect(1)
            .mount(&server)
            .await;
        let directory = tempfile::tempdir().expect("temporary input directory");
        let input_path = directory.path().join("benchmark.json");
        std::fs::write(
            &input_path,
            serde_json::to_vec(&serde_json::json!({
                "reportingPeriodId": period, "grossAnnualRevenueUnitId": unit
            }))
            .unwrap(),
        )
        .unwrap();
        let terminal = FakeTerminal::default();
        run_cli(
            &[
                "cad-cli",
                "--server-url",
                &server.uri(),
                "--allow-insecure-http",
                "--output",
                "json",
                "benchmark",
                "create",
                "--input",
                input_path.to_str().unwrap(),
            ],
            &credentials(),
            &terminal,
        )
        .await
        .expect("benchmark create should succeed");
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("POST {BENCHMARKS_PATH}"),
                format!("PUT {BENCHMARKS_UPDATE_PATH}/{id}")
            ]
        );
    }
}

#[tokio::test]
async fn benchmark_update_uses_the_singleton_id_in_its_url_and_body() {
    let server = mock_server().await;
    let benchmark_id = Uuid::from_u128(7);
    let reporting_period_id = Uuid::from_u128(8);
    let revenue_unit_id = Uuid::from_u128(9);
    let benchmark = serde_json::json!({
        "id": benchmark_id,
        "reportingPeriodId": reporting_period_id,
        "fullTimeEmployees": 42.0,
        "grossAnnualRevenue": null,
        "grossAnnualRevenueUnitId": revenue_unit_id,
        "highLevelSectorCode": "C",
        "lowLevelSectorCode": null,
        "location": "DENMARK",
        "sectorGroup": "INDUSTRY"
    });
    Mock::given(method("GET"))
        .and(path(BENCHMARKS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([benchmark])))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{BENCHMARKS_UPDATE_PATH}/{benchmark_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": benchmark_id,
            "reportingPeriodId": reporting_period_id,
            "fullTimeEmployees": 43.0,
            "grossAnnualRevenue": null,
            "grossAnnualRevenueUnitId": revenue_unit_id,
            "highLevelSectorCode": "C",
            "lowLevelSectorCode": null,
            "location": "DENMARK",
            "sectorGroup": "INDUSTRY"
        })))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("temporary input directory");
    let input_path = directory.path().join("benchmark.json");
    std::fs::write(
        &input_path,
        serde_json::to_vec(&serde_json::json!({
            "reportingPeriodId": reporting_period_id,
            "fullTimeEmployees": 43.0,
            "grossAnnualRevenue": null,
            "grossAnnualRevenueUnitId": revenue_unit_id,
            "highLevelSectorCode": "C",
            "lowLevelSectorCode": null,
            "location": "DENMARK"
        }))
        .expect("serializable benchmark input"),
    )
    .expect("benchmark input written");
    let input_path = input_path.to_str().expect("UTF-8 temporary path");
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "benchmark",
            "update",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("benchmark update should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {BENCHMARKS_PATH}"),
            format!("PUT {BENCHMARKS_UPDATE_PATH}/{benchmark_id}")
        ]
    );
    let requests = server
        .received_requests()
        .await
        .expect("mock server records requests");
    let put = requests
        .iter()
        .find(|request| request.url.path() == format!("{BENCHMARKS_UPDATE_PATH}/{benchmark_id}"))
        .expect("benchmark update request");
    let body: serde_json::Value =
        serde_json::from_slice(&put.body).expect("benchmark update body is JSON");
    assert_eq!(body["id"], benchmark_id.to_string());
    assert_eq!(body["fullTimeEmployees"], 43.0);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON")["id"],
        benchmark_id.to_string()
    );
}

#[tokio::test]
async fn reporting_period_create_serializes_input_and_returns_the_created_period() {
    let server = mock_server().await;
    let reporting_period_id = Uuid::from_u128(9);
    Mock::given(method("POST"))
        .and(path(REPORTING_PERIODS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": reporting_period_id,
            "description": "Financial year 2026",
            "shortName": "FY26",
            "startDate": "2026-01-01",
            "endDate": "2026-12-31",
            "isLocked": false
        })))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("temporary input directory");
    let input_path = directory.path().join("reporting-period.json");
    std::fs::write(
        &input_path,
        serde_json::to_vec(&serde_json::json!({
            "description": "Financial year 2026",
            "shortName": "FY26",
            "startDate": "2026-01-01",
            "endDate": "2026-12-31",
            "isLocked": false
        }))
        .expect("serializable reporting-period input"),
    )
    .expect("reporting-period input written");
    let input_path = input_path.to_str().expect("UTF-8 temporary path");
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "reporting-period",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("reporting-period creation should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("POST {REPORTING_PERIODS_PATH}")
        ]
    );
    let requests = server
        .received_requests()
        .await
        .expect("mock server records requests");
    let post = requests
        .iter()
        .find(|request| request.url.path() == REPORTING_PERIODS_PATH)
        .expect("reporting-period create request");
    let body: serde_json::Value = serde_json::from_slice(&post.body).expect("create body is JSON");
    assert_eq!(body["shortName"], "FY26");
    assert!(body.get("id").is_none());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON")["id"],
        reporting_period_id.to_string()
    );
}

#[tokio::test]
async fn activity_category_update_serializes_the_path_id_and_returns_the_updated_category() {
    let server = mock_server().await;
    let activity_category_id = Uuid::from_u128(10);
    let activity_group_id = Uuid::from_u128(11);
    Mock::given(method("PUT"))
        .and(path(format!(
            "{ACTIVITY_CATEGORIES_PATH}/{activity_category_id}"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": activity_category_id,
            "name": "Purchased Electricity",
            "description": "Electricity purchased for operations.",
            "inclusionCriteria": "Includes purchased electricity.",
            "exclusionCriteria": "Excludes onsite generation.",
            "activityCategoryType": "PURCHASED_ELECTRICITY",
            "activityGroupId": activity_group_id,
            "position": 0,
            "isIncluded": true,
            "isDefault": false,
            "ghgScopeType": "SCOPE_2",
            "countMeasurements": 0,
            "countActiveMeasurements": 0,
            "countDraftMeasurements": 0,
            "ghg_protocol_reference": "Scope 2",
            "iso_14064_reference": "6.3.1"
        })))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("temporary input directory");
    let input_path = directory.path().join("activity-category.json");
    std::fs::write(
        &input_path,
        serde_json::to_vec(&serde_json::json!({
            "name": "Purchased Electricity",
            "description": "Electricity purchased for operations.",
            "inclusionCriteria": "Includes purchased electricity.",
            "exclusionCriteria": "Excludes onsite generation.",
            "activityCategoryType": "PURCHASED_ELECTRICITY",
            "activityGroupName": "Scope 2",
            "activityGroupId": activity_group_id,
            "position": 0,
            "isIncluded": true
        }))
        .expect("serializable activity-category input"),
    )
    .expect("activity-category input written");
    let input_path = input_path.to_str().expect("UTF-8 temporary path");
    let terminal = FakeTerminal::default();
    let category_id = activity_category_id.to_string();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "activity-category",
            "update",
            &category_id,
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("activity-category update should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("PUT {ACTIVITY_CATEGORIES_PATH}/{activity_category_id}")
        ]
    );
    let requests = server
        .received_requests()
        .await
        .expect("mock server records requests");
    let update = requests
        .iter()
        .find(|request| {
            request.url.path() == format!("{ACTIVITY_CATEGORIES_PATH}/{activity_category_id}")
        })
        .expect("activity-category update request");
    let body: serde_json::Value =
        serde_json::from_slice(&update.body).expect("update body is JSON");
    assert_eq!(body["id"], activity_category_id.to_string());
    assert_eq!(body["activityCategoryType"], "PURCHASED_ELECTRICITY");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON")["id"],
        activity_category_id.to_string()
    );
}

#[tokio::test]
async fn activity_group_create_serializes_input_and_returns_the_created_group() {
    let server = mock_server().await;
    let activity_group_id = Uuid::from_u128(10);
    Mock::given(method("POST"))
        .and(path(ACTIVITY_GROUPS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": activity_group_id,
            "position": 0,
            "name": "Scope 1",
            "description": "Direct emissions"
        })))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("temporary input directory");
    let input_path = directory.path().join("activity-group.json");
    std::fs::write(
        &input_path,
        serde_json::to_vec(&serde_json::json!({
            "position": 0,
            "name": "Scope 1",
            "description": "Direct emissions"
        }))
        .expect("serializable activity-group input"),
    )
    .expect("activity-group input written");
    let input_path = input_path.to_str().expect("UTF-8 temporary path");
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "activity-group",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("activity-group creation should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("POST {ACTIVITY_GROUPS_PATH}")
        ]
    );
    let requests = server
        .received_requests()
        .await
        .expect("mock server records requests");
    let post = requests
        .iter()
        .find(|request| request.url.path() == ACTIVITY_GROUPS_PATH)
        .expect("activity-group create request");
    let body: serde_json::Value = serde_json::from_slice(&post.body).expect("create body is JSON");
    assert_eq!(body["name"], "Scope 1");
    assert!(body.get("id").is_none());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON")["id"],
        activity_group_id.to_string()
    );
}

#[tokio::test]
async fn organizational_unit_create_serializes_input_and_returns_the_created_unit() {
    let server = mock_server().await;
    let parent_id = Uuid::from_u128(10);
    let organizational_unit_id = Uuid::from_u128(11);
    Mock::given(method("POST"))
        .and(path(ORGANIZATIONAL_UNITS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": organizational_unit_id,
            "name": "Operations",
            "position": 0,
            "parentId": parent_id
        })))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("temporary input directory");
    let input_path = directory.path().join("organizational-unit.json");
    std::fs::write(
        &input_path,
        serde_json::to_vec(&serde_json::json!({
            "name": "Operations",
            "position": 0,
            "parentId": parent_id
        }))
        .expect("serializable organizational-unit input"),
    )
    .expect("organizational-unit input written");
    let input_path = input_path.to_str().expect("UTF-8 temporary path");
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "organizational-unit",
            "create",
            "--input",
            input_path,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("organizational-unit creation should succeed");

    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("POST {ORGANIZATIONAL_UNITS_PATH}")
        ]
    );
    let requests = server
        .received_requests()
        .await
        .expect("mock server records requests");
    let post = requests
        .iter()
        .find(|request| request.url.path() == ORGANIZATIONAL_UNITS_PATH)
        .expect("organizational-unit create request");
    let body: serde_json::Value = serde_json::from_slice(&post.body).expect("create body is JSON");
    assert_eq!(body["parentId"], parent_id.to_string());
    assert!(body.get("id").is_none());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON")["id"],
        organizational_unit_id.to_string()
    );
}

#[tokio::test]
async fn an_empty_collection_is_reported_as_a_warning() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "company",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("an empty list is not a failure");

    assert_eq!(
        terminal.statuses(),
        [(StatusKind::Warning, "no results".to_owned())]
    );
    assert_eq!(terminal.stdout().trim(), "[]");
}

/// Mounts an identity endpoint that resolves the company named by
/// `X-CAD-Company-Id`, as the platform does for an accessible company.
async fn company_selecting_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(|request: &wiremock::Request| {
            let selected = request
                .headers
                .get("X-CAD-Company-Id")
                .and_then(|value| value.to_str().ok())
                .map_or_else(|| Uuid::from_u128(1).to_string(), str::to_owned);
            ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "principal": {
                    "userId": Uuid::nil(),
                    "affiliatedCompanyId": COMPANY_ID
                },
                "companySelection": {
                    "resolvedCompanyId": selected,
                    "source": "HEADER"
                }
            }))
        })
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn a_company_scoped_command_with_company_id_makes_one_identity_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "principal": {
                "userId": Uuid::nil(),
                "affiliatedCompanyId": COMPANY_ID
            },
            "companySelection": {
                "resolvedCompanyId": COMPANY_ID,
                "source": "HEADER"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(ACTIVITY_GROUPS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--company-id",
            &COMPANY_ID.to_string(),
            "--output",
            "json",
            "activity-group",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("a scoped command with --company-id should succeed");

    let requests = server.received_requests().await.expect("recorded requests");
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(
            request
                .headers
                .get("X-CAD-Company-Id")
                .and_then(|value| value.to_str().ok()),
            Some(COMPANY_ID.to_string().as_str()),
            "{} {}",
            request.method,
            request.url.path()
        );
    }
}

#[tokio::test]
async fn a_session_level_command_with_company_id_sends_no_company_header_on_its_own_request() {
    let server = company_selecting_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--company-id",
            &COMPANY_ID.to_string(),
            "--output",
            "json",
            "company",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("company list should succeed");

    let requests = server.received_requests().await.expect("recorded requests");
    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {COMPANIES_PATH}")
        ]
    );
    assert!(requests[0].headers.contains_key("X-CAD-Company-Id"));
    assert!(
        !requests[1].headers.contains_key("X-CAD-Company-Id"),
        "the session-level request carries no company"
    );
}

#[tokio::test]
async fn a_rejected_key_with_company_id_exits_with_the_authentication_code() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({"msg": "no"})))
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--company-id",
            &COMPANY_ID.to_string(),
            "activity-group",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("a rejected key must fail");

    assert!(
        matches!(error, CliError::Authentication { .. }),
        "{error:?}"
    );
    assert_eq!(error.exit_code(), std::process::ExitCode::from(3));
}

#[tokio::test]
async fn a_company_refused_with_a_403_with_company_id_exits_with_the_api_code() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(ResponseTemplate::new(403).set_body_json(serde_json::json!({"msg": "no"})))
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();

    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--company-id",
            &COMPANY_ID.to_string(),
            "activity-group",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("a refused company must fail");

    assert!(matches!(error, CliError::Api { .. }), "{error:?}");
    assert_eq!(error.exit_code(), std::process::ExitCode::from(4));
    assert!(error.to_string().contains("HTTP 403"));
}

#[tokio::test]
async fn a_company_the_platform_resolves_differently_fails_as_an_api_error() {
    // The identity answers for its own company, whatever was requested.
    let server = mock_server().await;
    let other = Uuid::from_u128(0x99);
    let terminal = FakeTerminal::default();

    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--company-id",
            &other.to_string(),
            "activity-group",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("an unresolved company must fail");

    assert!(matches!(error, CliError::Api { .. }), "{error:?}");
    assert_eq!(error.exit_code(), std::process::ExitCode::from(4));
    assert!(error.to_string().contains(&other.to_string()));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")]
    );
}

#[tokio::test]
async fn missing_credentials_fail_before_any_request() {
    let terminal = FakeTerminal::default();
    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            "https://staging.carbonaltdelete.eu",
            "company",
            "list",
        ],
        &FakeEnvironment::default(),
        &terminal,
    )
    .await
    .expect_err("missing credentials must fail");

    assert!(matches!(error, CliError::AuthConfig { .. }));
    assert!(
        error
            .to_string()
            .contains("no credentials for https://staging.carbonaltdelete.eu"),
        "{error}"
    );
    assert_eq!(terminal.stdout(), "");
}

#[tokio::test]
async fn without_a_profile_or_a_server_a_command_says_how_to_choose_one() {
    let terminal = FakeTerminal::default();
    let error = run_cli(&["cad-cli", "company", "list"], &credentials(), &terminal)
        .await
        .expect_err("no profile and no server must fail");

    assert!(matches!(error, CliError::Config { .. }), "{error:?}");
    assert_eq!(error.exit_code(), std::process::ExitCode::from(2));
    assert_eq!(
        error.to_string(),
        "configuration error: no profile is selected; run `cad-cli use profile <name>` \
         (production, staging, dev, or a name of your own), pass --profile, or set \
         CAD_SERVER_URL with CAD_API_KEY and CAD_API_SECRET"
    );
    assert_eq!(terminal.stdout(), "");
}

#[tokio::test]
async fn delete_outside_a_tty_refuses_without_yes() {
    let server = mock_server().await;
    let terminal = FakeTerminal::default();

    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "custom-field",
            "delete",
            &Uuid::nil().to_string(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("a non-interactive delete must be refused");

    assert!(matches!(error, CliError::Input(_)));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")],
        "only the machine identity check may reach the server"
    );
    assert_eq!(terminal.stdout(), "");
}

#[tokio::test]
async fn unreadable_input_fails_before_the_identity_request() {
    let terminal = FakeTerminal::default();
    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            "https://staging.carbonaltdelete.eu",
            "report",
            "create",
            "--input",
            "definitely-missing.json",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect_err("a missing input file must fail");

    // No fixture server exists, so reaching the network would hang or connect-fail
    // instead of producing this error.
    assert!(matches!(error, CliError::Input(_)));
    assert!(error.to_string().contains("definitely-missing.json"));
}

#[tokio::test]
async fn update_check_needs_no_platform_configuration_and_renders_its_result() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/releases/latest"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "tag_name": "v99.0.0",
            "assets": [],
        })))
        .expect(1)
        .mount(&server)
        .await;
    // Deliberately no CAD credentials or server: `update` must not resolve them.
    let environment = FakeEnvironment(HashMap::from([(
        crate::exec::update::URL_VARIABLE.to_owned(),
        format!("{}/releases/latest", server.uri()),
    )]));
    let terminal = FakeTerminal::default();

    let status = run_cli_status(
        &["cad-cli", "--output", "json", "update", "--check"],
        &environment,
        &terminal,
    )
    .await
    .expect("the check succeeds");

    assert_eq!(status, crate::cmds::update::UPDATE_AVAILABLE_STATUS);
    let stdout: serde_json::Value =
        serde_json::from_str(&terminal.stdout()).expect("stdout is JSON");
    assert_eq!(stdout["latest"], "99.0.0");
    assert_eq!(stdout["current"], env!("CARGO_PKG_VERSION"));
    assert_eq!(stdout["updateAvailable"], true);
    assert_eq!(stdout["updated"], false);
    let statuses = terminal.statuses();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].0, StatusKind::Info);
    assert!(statuses[0].1.starts_with("cad-cli 99.0.0 is available"));
}

/// A credentials file holding a login for the profile `work`, which is the
/// active profile and whose server is `origin`, all in `dir`.
fn store_with_login(
    origin: &str,
    dir: &std::path::Path,
) -> (crate::support::credentials::CredentialStore, ProfileStore) {
    use crate::support::credentials::{CredentialStore, FileBackend, StoredCredential};

    let store = CredentialStore::new(
        None,
        Some(FileBackend::new(
            dir.join("cad-cli").join("credentials.json"),
        )),
    );
    let work: ProfileName = "work".parse().unwrap();
    store
        .save_in_file(
            &work,
            &StoredCredential::api_key(
                origin.to_owned(),
                Uuid::from_u128(0xaa),
                secrecy::SecretString::from("cad_aks_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCde"),
                Uuid::nil().into(),
                jiff::Timestamp::now(),
            ),
        )
        .unwrap();
    let profiles = ProfileStore::new(Some(dir.join("cad-cli").join("profiles.json")));
    let mut set = ProfileSet::default();
    set.insert(
        work.clone(),
        Profile {
            url: origin.to_owned(),
            allow_insecure_http: true,
            login: None,
            company: None,
        },
    );
    set.activate(work);
    profiles.save(&set).unwrap();
    (store, profiles)
}

async fn run_with_store(
    arguments: &[&str],
    environment: &FakeEnvironment,
    store: &crate::support::credentials::CredentialStore,
    profiles: &ProfileStore,
    terminal: &FakeTerminal,
) -> Result<u8, CliError> {
    let matches = Cli::command()
        .try_get_matches_from(arguments)
        .expect("arguments parse");
    let cli = Cli::from_arg_matches(&matches).expect("arguments map to Cli");
    execute(cli, &matches, environment, store, profiles, terminal).await
}

fn bearer(request: &wiremock::Request) -> String {
    request
        .headers
        .get("authorization")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

const STORED_BEARER: &str = "Bearer 00000000-0000-0000-0000-0000000000aa.cad_aks_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCde";

#[tokio::test]
async fn a_command_runs_on_the_active_profiles_server_with_its_stored_login() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    let terminal = FakeTerminal::default();

    // No server, no profile and no credentials on the command line or in the
    // environment: the active profile supplies all three.
    let status = run_with_store(
        &["cad-cli", "--output", "json", "company", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect("the active profile is enough");

    assert_eq!(status, 0);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {COMPANIES_PATH}")
        ]
    );
    assert!(
        requests
            .iter()
            .all(|request| bearer(request) == STORED_BEARER)
    );
}

#[tokio::test]
async fn the_environment_beats_the_stored_login() {
    let server = mock_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());

    run_with_store(
        &["cad-cli", "--output", "json", "use", "--check"],
        &credentials(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect("the environment's key is used");

    // The identity request, then the account's e-mail.
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(bearer(request), format!("Bearer {}.secret", Uuid::nil()));
    }
}

#[tokio::test]
async fn a_server_given_by_flag_selects_the_profile_whose_server_it_is() {
    let server = mock_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());

    // Make another profile the active one: only the server picks `work`.
    let mut set = profiles.load().unwrap();
    set.insert(
        "other".parse().unwrap(),
        Profile {
            url: "https://other.example.test".to_owned(),
            allow_insecure_http: false,
            login: None,
            company: None,
        },
    );
    set.activate("other".parse().unwrap());
    profiles.save(&set).unwrap();

    run_with_store(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--output",
            "json",
            "use",
            "--check",
        ],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect("the profile whose server it is supplies the login and the opt-in");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|request| bearer(request) == STORED_BEARER)
    );
}

#[tokio::test]
async fn a_foreign_server_never_receives_the_active_profiles_key() {
    let server = mock_server().await;
    let foreign = mock_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());

    // `CAD_SERVER_URL` names another server while `work` is active.
    let environment = FakeEnvironment(HashMap::from([(
        "CAD_SERVER_URL".to_owned(),
        foreign.uri(),
    )]));
    let error = run_with_store(
        &["cad-cli", "--allow-insecure-http", "use", "--check"],
        &environment,
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("no stored login may be used for a server that is not the profile's");
    assert!(matches!(error, CliError::AuthConfig { .. }), "{error}");
    assert!(
        error.to_string().contains(&format!(
            "no credentials for {}; set CAD_API_KEY and CAD_API_SECRET, or create a profile \
             with `cad-cli use profile <name> --url {}`",
            foreign.uri(),
            foreign.uri()
        )),
        "{error}"
    );
    assert!(foreign.received_requests().await.unwrap().is_empty());
    assert!(server.received_requests().await.unwrap().is_empty());

    // An explicit profile together with a foreign server fails outright.
    let error = run_with_store(
        &[
            "cad-cli",
            "--profile",
            "work",
            "--server-url",
            &foreign.uri(),
            "--allow-insecure-http",
            "use",
            "--check",
        ],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("an explicit profile logs in to its own server only");
    assert_eq!(
        error.to_string(),
        format!(
            "configuration error: profile work logs in to {}, not {}",
            server.uri(),
            foreign.uri()
        )
    );
    assert!(foreign.received_requests().await.unwrap().is_empty());
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_profile_without_a_login_fails_before_a_request_naming_the_way_out() {
    let server = mock_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (_, profiles) = store_with_login(&server.uri(), dir.path());
    let store = crate::support::credentials::memory::empty_store();

    let error = run_with_store(
        &["cad-cli", "use", "--check"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("no credentials anywhere");

    assert!(matches!(error, CliError::AuthConfig { .. }));
    assert_eq!(error.exit_code(), std::process::ExitCode::from(2));
    assert_eq!(
        error.to_string(),
        "authentication configuration error: profile work has no login; run `cad-cli use \
         profile work --login`, or set CAD_API_KEY and CAD_API_SECRET"
    );
    assert_eq!(request_paths(&server).await, Vec::<String>::new());
}

/// Gives the profile `work` a company.
fn choose_company(profiles: &ProfileStore, company: Uuid) {
    let mut set = profiles.load().unwrap();
    let work: ProfileName = "work".parse().unwrap();
    let mut profile = set.get(&work).unwrap().clone();
    profile.company = Some(crate::support::profiles::Company {
        id: company.into(),
        name: Some("Acme GmbH".to_owned()),
    });
    set.insert(work, profile);
    profiles.save(&set).unwrap();
}

#[tokio::test]
async fn a_company_scoped_command_without_a_company_is_refused_before_any_request() {
    let server = mock_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());

    // With a profile in use, the error names it.
    let error = run_with_store(
        &["cad-cli", "activity-group", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("the platform's own choice of company is not used");
    assert!(matches!(error, CliError::Config { .. }), "{error:?}");
    assert_eq!(error.exit_code(), std::process::ExitCode::from(2));
    assert_eq!(
        error.to_string(),
        "configuration error: no company is selected for profile work; run `cad-cli use \
         company <name|id>`, or pass --company-id or set CAD_COMPANY_ID"
    );

    // With no profile, the error names the flag and the variable only.
    let environment = FakeEnvironment(HashMap::from([
        ("CAD_API_KEY".into(), Uuid::nil().to_string()),
        ("CAD_API_SECRET".into(), "secret".into()),
    ]));
    let error = run_with_store(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--profile",
            "work",
            "reporting-period",
            "list",
        ],
        &environment,
        &store,
        &ProfileStore::new(None),
        &FakeTerminal::default(),
    )
    .await
    .expect_err("there is no profile in a store that has none");
    assert!(error.to_string().contains("there is no profile work"));
    let error = run_with_store(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "reporting-period",
            "list",
        ],
        &environment,
        &store,
        &ProfileStore::new(None),
        &FakeTerminal::default(),
    )
    .await
    .expect_err("a server without a profile has no company either");
    assert_eq!(
        error.to_string(),
        "configuration error: no company is selected; pass --company-id or set CAD_COMPANY_ID"
    );

    assert_eq!(
        request_paths(&server).await,
        Vec::<String>::new(),
        "every refusal happens before the connection"
    );
}

#[tokio::test]
async fn a_session_level_command_needs_no_company() {
    let server = mock_server().await;
    for (path_, group) in [
        (COMPANIES_PATH, "company"),
        (COMPANY_TEMPLATES_PATH, "company-template"),
    ] {
        Mock::given(method("GET"))
            .and(path(path_))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let (store, profiles) = store_with_login(&server.uri(), dir.path());
        run_with_store(
            &["cad-cli", "--output", "json", group, "list"],
            &FakeEnvironment::default(),
            &store,
            &profiles,
            &FakeTerminal::default(),
        )
        .await
        .unwrap_or_else(|error| panic!("{group} list: {error}"));
    }
    for request in server.received_requests().await.unwrap() {
        assert!(
            !request.headers.contains_key("X-CAD-Company-Id"),
            "{}",
            request.url.path()
        );
    }
}

#[tokio::test]
async fn the_profiles_company_is_sent_in_the_one_identity_request_and_the_flag_beats_it() {
    let server = company_selecting_server().await;
    Mock::given(method("GET"))
        .and(path(ACTIVITY_GROUPS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    choose_company(&profiles, COMPANY_ID);

    run_with_store(
        &["cad-cli", "--output", "json", "activity-group", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect("the profile's company is enough");
    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            format!("GET {ACTIVITY_GROUPS_PATH}")
        ]
    );
    for request in server.received_requests().await.unwrap() {
        assert_eq!(
            request
                .headers
                .get("X-CAD-Company-Id")
                .and_then(|value| value.to_str().ok()),
            Some(COMPANY_ID.to_string().as_str())
        );
    }

    let other = Uuid::from_u128(0x77);
    run_with_store(
        &[
            "cad-cli",
            "--company-id",
            &other.to_string(),
            "--output",
            "json",
            "activity-group",
            "list",
        ],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect("the flag beats the profile");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 4);
    for request in &requests[2..] {
        assert_eq!(
            request
                .headers
                .get("X-CAD-Company-Id")
                .and_then(|value| value.to_str().ok()),
            Some(other.to_string().as_str())
        );
    }
}

#[tokio::test]
async fn use_writes_its_data_to_stdout_and_its_lines_to_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let origin = "http://127.0.0.1:1";
    let (store, profiles) = store_with_login(origin, dir.path());
    let terminal = FakeTerminal::default();

    let status = run_with_store(
        &[
            "cad-cli", "--output", "json", "use", "profile", "work", "--forget",
        ],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect("forgetting needs no server");

    assert_eq!(status, 0);
    let stdout: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(
        stdout,
        serde_json::json!({"profile": "work", "removed": ["file"], "wasActive": true})
    );
    let statuses = terminal.statuses();
    assert_eq!(statuses[0].0, StatusKind::Success);
    assert!(statuses[0].1.contains("forgot profile work"));
    assert!(!dir.path().join("cad-cli").join("credentials.json").exists());
    assert!(profiles.load().unwrap().is_empty());
}

#[tokio::test]
async fn a_profile_not_in_the_file_fails_naming_the_command_that_creates_it() {
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login("http://127.0.0.1:1", dir.path());
    let error = run_with_store(
        &["cad-cli", "--profile", "nope", "company", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("the profile does not exist");
    assert_eq!(
        error.to_string(),
        "configuration error: there is no profile nope; create it with `cad-cli use profile nope`"
    );
}

const OTHER_COMPANY_ID: Uuid = Uuid::from_u128(0x0000_0000_0000_0000_0000_0000_0000_0077);
const USER_ROLES_PATH: &str = "/api/accounts/v1/user-roles";

/// A platform where the key's user has a company of their own, `COMPANY_ID`,
/// and an expert role in `OTHER_COMPANY_ID`, and lists no reporting periods.
async fn two_company_server() -> MockServer {
    let company = |id: Uuid, name: &str| {
        serde_json::json!({
            "id": id,
            "name": name,
            "displayName": name,
            "createdAt": "2026-01-01T00:00:00Z",
            "isConsultingCompany": false,
            "isDemoCompany": false,
            "availableClientCompanies": null,
            "companyStatus": "ACTIVE"
        })
    };
    let server = company_selecting_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            company(OTHER_COMPANY_ID, "Other AG"),
            company(COMPANY_ID, "Acme GmbH"),
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(USER_ROLES_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": Uuid::from_u128(1),
                "userId": Uuid::nil(),
                "companyId": OTHER_COMPANY_ID,
                "userRole": "EXPERT"
            }])),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(REPORTING_PERIODS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    server
}

fn company_header(request: &wiremock::Request) -> Option<String> {
    request
        .headers
        .get("X-CAD-Company-Id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

#[tokio::test]
async fn company_id_dash_picks_a_company_for_this_command_and_saves_nothing() {
    let server = two_company_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    choose_company(&profiles, OTHER_COMPANY_ID);
    let saved = std::fs::read(dir.path().join("cad-cli").join("profiles.json")).unwrap();
    // The person picks the first of the list, Acme; the cursor starts on the
    // profile's company, the second.
    let terminal = FakeTerminal::picking(&[0]);

    run_with_store(
        &[
            "cad-cli",
            "--output",
            "json",
            "--company-id",
            "-",
            "reporting-period",
            "list",
        ],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect("the picked company is used");

    assert_eq!(
        terminal.menus(),
        [(
            "Company:".to_owned(),
            vec![
                format!("Acme GmbH  {COMPANY_ID}"),
                format!("Other AG  {OTHER_COMPANY_ID}"),
            ],
            1
        )]
    );
    let requests = server.received_requests().await.unwrap();
    // The key, the companies and the roles with no company; then the access
    // to the picked one, and the command.
    assert_eq!(requests.len(), 5, "{:?}", request_paths(&server).await);
    assert!(
        requests[..3]
            .iter()
            .all(|request| company_header(request).is_none())
    );
    assert_eq!(requests[3].url.path(), IDENTITY_PATH);
    assert_eq!(requests[4].url.path(), REPORTING_PERIODS_PATH);
    for request in &requests[3..] {
        assert_eq!(company_header(request), Some(COMPANY_ID.to_string()));
    }
    assert_eq!(
        std::fs::read(dir.path().join("cad-cli").join("profiles.json")).unwrap(),
        saved,
        "the pick is for this command only"
    );
}

#[tokio::test]
async fn company_id_dash_beats_the_environment_and_gives_up_with_the_picker() {
    let server = two_company_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    // `credentials()` has CAD_COMPANY_ID too; `-` asks instead.
    let terminal = FakeTerminal::picking(&[]);
    let environment = FakeEnvironment(HashMap::from([(
        "CAD_COMPANY_ID".to_owned(),
        COMPANY_ID.to_string(),
    )]));

    let error = run_with_store(
        &["cad-cli", "--company-id", "-", "reporting-period", "list"],
        &environment,
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect_err("the list was not answered");

    assert_eq!(terminal.menus().len(), 1);
    assert!(matches!(error, CliError::Input(_)), "{error}");
    // Nothing was requested for a company, and the command never ran.
    assert!(
        !request_paths(&server)
            .await
            .contains(&format!("GET {REPORTING_PERIODS_PATH}"))
    );
}

#[tokio::test]
async fn company_id_dash_without_a_terminal_names_what_to_pass_and_requests_nothing() {
    let server = two_company_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());

    let error = run_with_store(
        &["cad-cli", "--company-id", "-", "reporting-period", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &FakeTerminal::default(),
    )
    .await
    .expect_err("there is no one to ask");

    assert!(matches!(error, CliError::Input(_)), "{error}");
    assert_eq!(
        error.to_string(),
        "invalid input: `-` picks a company at a terminal, and there is none; pass --company-id \
         <ID> or set CAD_COMPANY_ID"
    );
    assert_eq!(request_paths(&server).await, Vec::<String>::new());
}

#[tokio::test]
async fn company_id_dash_on_a_command_that_acts_on_no_company_is_a_usage_error() {
    let server = two_company_server().await;
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    let terminal = FakeTerminal::picking(&[0]);

    let error = run_with_store(
        &["cad-cli", "--company-id", "-", "company", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect_err("`company list` acts on no company");

    assert!(matches!(error, CliError::Input(_)), "{error}");
    assert_eq!(
        error.to_string(),
        "invalid input: --company-id - picks a company, and this command acts on none"
    );
    assert_eq!(terminal.menus(), []);
    assert_eq!(request_paths(&server).await, Vec::<String>::new());
}

#[tokio::test]
async fn company_id_dash_when_the_login_can_act_on_no_company_says_so() {
    let server = two_company_server().await;
    server.reset().await;
    Mock::given(method("GET"))
        .and(path(IDENTITY_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "principal": {"userId": Uuid::nil(), "affiliatedCompanyId": COMPANY_ID},
            "companySelection": {"resolvedCompanyId": COMPANY_ID, "source": "DEFAULT"}
        })))
        .mount(&server)
        .await;
    for endpoint in [COMPANIES_PATH, USER_ROLES_PATH] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
    }
    let dir = tempfile::tempdir().unwrap();
    let (store, profiles) = store_with_login(&server.uri(), dir.path());
    let terminal = FakeTerminal::picking(&[0]);

    let error = run_with_store(
        &["cad-cli", "--company-id", "-", "reporting-period", "list"],
        &FakeEnvironment::default(),
        &store,
        &profiles,
        &terminal,
    )
    .await
    .expect_err("there is nothing to pick");

    assert_eq!(
        error.to_string(),
        "invalid input: your login cannot pick a company; it can act on no company"
    );
    assert_eq!(terminal.menus(), []);
}

/// The environment of a stateless run against `server`: the credentials, the
/// company and the server all given outright, no profile named.
fn stateless_environment(server: &MockServer) -> FakeEnvironment {
    let mut environment = credentials();
    environment.0.insert("CAD_SERVER_URL".into(), server.uri());
    environment
}

/// A configuration directory whose `profiles.json` is `content`.
fn profiles_file(content: &str) -> (tempfile::TempDir, ProfileStore) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cad-cli").join("profiles.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, content).unwrap();
    (dir, ProfileStore::new(Some(path)))
}

async fn company_list_server() -> MockServer {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    server
}

async fn company_list(
    environment: &FakeEnvironment,
    profiles: &ProfileStore,
    terminal: &FakeTerminal,
) -> Result<u8, CliError> {
    run_with_store(
        &[
            "cad-cli",
            "--allow-insecure-http",
            "--output",
            "json",
            "company",
            "list",
        ],
        environment,
        &empty_store(),
        profiles,
        terminal,
    )
    .await
}

#[tokio::test]
async fn a_stateless_run_ignores_a_profiles_file_that_cannot_be_read() {
    let server = company_list_server().await;
    let (dir, profiles) = profiles_file("this is not JSON");
    let terminal = FakeTerminal::default();

    company_list(&stateless_environment(&server), &profiles, &terminal)
        .await
        .expect("a stateless run needs no profile");

    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).expect("stdout is JSON"),
        serde_json::json!([])
    );
    let statuses = terminal.statuses();
    assert_eq!(statuses.len(), 2, "{statuses:?}");
    assert_eq!(statuses[0].0, StatusKind::Warning);
    let file = dir.path().join("cad-cli").join("profiles.json");
    assert!(
        statuses[0].1.starts_with(&format!(
            "ignoring profiles: {} is not a profiles file (",
            file.display()
        )),
        "{statuses:?}"
    );
    assert_eq!(statuses[1], (StatusKind::Warning, "no results".to_owned()));
}

#[tokio::test]
async fn a_readable_profiles_file_gives_no_warning_in_a_stateless_run() {
    let server = company_list_server().await;
    let (_dir, profiles) = profiles_file("");
    profiles.save(&ProfileSet::default()).unwrap();
    let terminal = FakeTerminal::default();

    company_list(&stateless_environment(&server), &profiles, &terminal)
        .await
        .expect("a stateless run succeeds");

    assert_eq!(
        terminal.statuses(),
        [(StatusKind::Warning, "no results".to_owned())]
    );
}

#[tokio::test]
async fn a_named_profile_does_not_make_a_run_stateless() {
    let server = company_list_server().await;
    let (dir, profiles) = profiles_file("this is not JSON");
    let mut environment = stateless_environment(&server);
    environment.0.insert("CAD_PROFILE".into(), "work".into());
    let terminal = FakeTerminal::default();

    let error = company_list(&environment, &profiles, &terminal)
        .await
        .expect_err("the profile named needs the file");

    let file = dir.path().join("cad-cli").join("profiles.json");
    assert!(
        error.to_string().contains(&file.display().to_string()),
        "{error}"
    );
    assert_eq!(terminal.statuses(), []);
}

#[tokio::test]
async fn a_run_with_no_server_given_needs_the_profiles_file() {
    let server = company_list_server().await;
    let (dir, profiles) = profiles_file("this is not JSON");
    let mut environment = stateless_environment(&server);
    environment.0.remove("CAD_SERVER_URL");
    let terminal = FakeTerminal::default();

    let error = company_list(&environment, &profiles, &terminal)
        .await
        .expect_err("the server comes from a profile");

    let file = dir.path().join("cad-cli").join("profiles.json");
    assert!(
        error.to_string().contains(&file.display().to_string()),
        "{error}"
    );
    assert_eq!(terminal.statuses(), []);
}

#[tokio::test]
async fn a_run_without_the_environment_credentials_needs_the_profiles_file() {
    let server = company_list_server().await;
    let (dir, profiles) = profiles_file("this is not JSON");
    let mut environment = stateless_environment(&server);
    environment.0.remove("CAD_API_KEY");
    environment.0.remove("CAD_API_SECRET");
    let terminal = FakeTerminal::default();

    let error = company_list(&environment, &profiles, &terminal)
        .await
        .expect_err("the login comes from a profile");

    let file = dir.path().join("cad-cli").join("profiles.json");
    assert!(
        error.to_string().contains(&file.display().to_string()),
        "{error}"
    );
    assert_eq!(terminal.statuses(), []);
}

#[tokio::test]
async fn status_commands_list_the_three_company_collections() {
    let id = Uuid::from_u128(1);
    for (command, endpoint, item) in [
        (
            "status",
            "/api/statuses/v1/statuses",
            serde_json::json!({"id":id,"name":"Complete","description":"Done","statusGroupId":id,"queryId":id,"isAchieved":true,"position":0}),
        ),
        (
            "status-group",
            "/api/statuses/v1/status-groups",
            serde_json::json!({"id":id,"name":"Group","statusSetId":null,"warnings":0,"position":1}),
        ),
        (
            "status-set",
            "/api/statuses/v1/status-sets",
            serde_json::json!({"id":id,"name":"Set","reportingPeriodId":null,"warnings":2,"position":0}),
        ),
    ] {
        let server = mock_server().await;
        Mock::given(method("GET"))
            .and(path(endpoint))
            .and(wiremock::matchers::header(
                "x-cad-company-id",
                COMPANY_ID.to_string(),
            ))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!([item.clone()])),
            )
            .expect(1)
            .mount(&server)
            .await;
        let terminal = FakeTerminal::default();
        run_cli(
            &[
                "cad-cli",
                "--server-url",
                &server.uri(),
                "--allow-insecure-http",
                "--output",
                "json",
                command,
                "list",
            ],
            &credentials(),
            &terminal,
        )
        .await
        .expect("status command succeeds");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            serde_json::json!([item])
        );
        assert_eq!(
            request_paths(&server).await,
            [format!("GET {IDENTITY_PATH}"), format!("GET {endpoint}")]
        );
    }
}

#[tokio::test]
async fn status_tree_resolves_three_requests_as_json_and_a_readable_table() {
    let server = mock_server().await;
    let id = Uuid::from_u128(1);
    for (endpoint, item) in [
        (
            "/api/statuses/v1/statuses",
            serde_json::json!({"id":id,"name":"Complete","description":"Done","statusGroupId":id,"queryId":id,"isAchieved":true,"position":0}),
        ),
        (
            "/api/statuses/v1/status-groups",
            serde_json::json!({"id":id,"name":"Group","statusSetId":id,"warnings":0,"position":0}),
        ),
        (
            "/api/statuses/v1/status-sets",
            serde_json::json!({"id":id,"name":"Set","reportingPeriodId":null,"warnings":0,"position":0}),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([item])))
            .expect(2)
            .mount(&server)
            .await;
    }
    let json_terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "status",
            "tree",
        ],
        &credentials(),
        &json_terminal,
    )
    .await
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&json_terminal.stdout()).unwrap();
    assert_eq!(
        value["sets"][0]["groups"][0]["statuses"][0]["name"],
        "Complete"
    );
    Mock::given(method("GET"))
        .and(path(COMPANIES_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": COMPANY_ID, "name": "Acme", "displayName": null,
                "createdAt": "2026-01-01T00:00:00Z", "isConsultingCompany": false,
                "isDemoCompany": false, "availableClientCompanies": null, "companyStatus": "ACTIVE"
            }])),
        )
        .expect(1)
        .mount(&server)
        .await;
    let table_terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "status",
            "tree",
        ],
        &credentials(),
        &table_terminal,
    )
    .await
    .unwrap();
    let table = table_terminal.stdout();
    assert!(table.contains("Set") && table.contains("Group") && table.contains("Complete"));
    assert!(table.contains("Done"));
    let header = table.lines().next().expect("table header");
    let company_heading = header.find("Status Acme").expect("company heading");
    let ok_heading = header.find("OK?").expect("status indicator heading");
    assert!(company_heading < ok_heading);
    assert!(
        table
            .lines()
            .any(|line| line.contains("Complete") && line.contains("OK"))
    );
    assert_eq!(
        value["sets"][0]["groups"][0]["statuses"][0]["isAchieved"],
        true
    );
    assert!(table.contains("+-- Group"));
    assert!(
        table.contains("    +-- Complete"),
        "status should be indented below its group: {table}"
    );
}

#[tokio::test]
async fn status_tree_returns_no_partial_result_if_one_request_fails() {
    let server = mock_server().await;
    for endpoint in [
        "/api/statuses/v1/statuses",
        "/api/statuses/v1/status-groups",
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/api/statuses/v1/status-sets"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();
    let result = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "status",
            "tree",
        ],
        &credentials(),
        &terminal,
    )
    .await;
    assert!(result.is_err());
    assert_eq!(terminal.stdout(), "");
}

fn target_set_fixture() -> serde_json::Value {
    serde_json::json!({"id":Uuid::from_u128(71),"companySize":"SME","targetType":"CUSTOM","targetTerm":"NEAR_TERM","reportingPeriodId":null,"targetYear":2030,"position":0,"baseYear":2020,"baseYearTotalEmissions":100.0,"targetYearTotalEmissions":50.0,"reductionPercentage":50.0})
}

fn target_fixture() -> serde_json::Value {
    serde_json::json!({"id":Uuid::from_u128(72),"targetMetric":"PERCENT_REDUCTION_PER_YEAR","targetValue":3.0,"name":"Scope 1","targetSetId":Uuid::from_u128(71),"baseYearTotalEmissions":100.0,"reductionPercentage":50.0,"targetYearTotalEmissions":50.0,"position":0})
}

#[tokio::test]
async fn target_reads_and_create_use_current_routes() {
    for (command, endpoint, payload, expected) in [
        (
            "read",
            "/api/targets/v2/target-sets",
            serde_json::json!([target_set_fixture()]),
            target_set_fixture(),
        ),
        (
            "create",
            "/api/targets/v1/target-sets",
            target_set_fixture(),
            target_set_fixture(),
        ),
    ] {
        let server = mock_server().await;
        let method_name = if command == "create" { "POST" } else { "GET" };
        Mock::given(method(method_name))
            .and(path(endpoint))
            .respond_with(
                ResponseTemplate::new(if command == "create" { 201 } else { 200 })
                    .set_body_json(payload),
            )
            .expect(1)
            .mount(&server)
            .await;
        let terminal = FakeTerminal::default();
        run_cli(
            &[
                "cad-cli",
                "--server-url",
                &server.uri(),
                "--allow-insecure-http",
                "--output",
                "json",
                "target-set",
                command,
            ],
            &credentials(),
            &terminal,
        )
        .await
        .unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            expected
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{method_name} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
async fn target_list_and_year_range_resolve_the_singleton_set() {
    for (command, suffix, payload) in [
        ("list", "targets", serde_json::json!([target_fixture()])),
        (
            "year-range",
            "target-year-range",
            serde_json::json!({"minYear":2025,"maxYear":2050}),
        ),
    ] {
        let server = mock_server().await;
        Mock::given(method("GET"))
            .and(path("/api/targets/v2/target-sets"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!([target_set_fixture()])),
            )
            .expect(1)
            .mount(&server)
            .await;
        let endpoint = format!(
            "/api/targets/v1/target-sets/{}/{suffix}",
            Uuid::from_u128(71)
        );
        Mock::given(method("GET"))
            .and(path(&endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let terminal = FakeTerminal::default();
        run_cli(
            &[
                "cad-cli",
                "--server-url",
                &server.uri(),
                "--allow-insecure-http",
                "--output",
                "json",
                if command == "list" {
                    "target"
                } else {
                    "target-set"
                },
                command,
            ],
            &credentials(),
            &terminal,
        )
        .await
        .unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                "GET /api/targets/v2/target-sets".into(),
                format!("GET {endpoint}")
            ]
        );
    }
}

#[tokio::test]
async fn target_updates_put_ids_in_url_and_body() {
    for is_set in [true, false] {
        let server = mock_server().await;
        let id = Uuid::from_u128(if is_set { 71 } else { 72 });
        if is_set {
            Mock::given(method("GET"))
                .and(path("/api/targets/v2/target-sets"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(serde_json::json!([target_set_fixture()])),
                )
                .expect(1)
                .mount(&server)
                .await;
        }
        let endpoint = if is_set {
            format!("/api/targets/v1/target-sets/{id}")
        } else {
            format!("/api/targets/v1/target/{id}")
        };
        let input = if is_set {
            serde_json::json!({"companySize":"SME","targetType":"CUSTOM","targetTerm":"NEAR_TERM","reportingPeriodId":null,"targetYear":2030,"position":0})
        } else {
            serde_json::json!({"targetMetric":"PERCENT_REDUCTION_PER_YEAR","targetValue":3.0})
        };
        let mut wire = input.clone();
        wire["id"] = serde_json::json!(id);
        Mock::given(method("PUT"))
            .and(path(&endpoint))
            .and(body_json(wire))
            .respond_with(ResponseTemplate::new(200).set_body_json(if is_set {
                target_set_fixture()
            } else {
                target_fixture()
            }))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let id_text = id.to_string();
        let server_uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &server_uri,
            "--allow-insecure-http",
            "--output",
            "json",
            if is_set { "target-set" } else { "target" },
            "update",
        ];
        if !is_set {
            args.push(&id_text);
        }
        args.extend(["--input", file.to_str().unwrap()]);
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap()["id"],
            id_text
        );
    }
}

#[tokio::test]
async fn target_set_read_rejects_empty_or_ambiguous_collections() {
    for payload in [
        serde_json::json!([]),
        serde_json::json!([target_set_fixture(), target_set_fixture()]),
    ] {
        let server = mock_server().await;
        Mock::given(method("GET"))
            .and(path("/api/targets/v2/target-sets"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .expect(1)
            .mount(&server)
            .await;
        let terminal = FakeTerminal::default();
        let result = run_cli(
            &[
                "cad-cli",
                "--server-url",
                &server.uri(),
                "--allow-insecure-http",
                "--output",
                "json",
                "target-set",
                "read",
            ],
            &credentials(),
            &terminal,
        )
        .await;
        assert!(result.is_err());
        assert_eq!(terminal.stdout(), "");
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // The table covers the complete tags request contract.
async fn tags_commands_use_expected_routes_and_wire_bodies() {
    let id = Uuid::from_u128(71);
    let id_text = id.to_string();
    let field = serde_json::json!({"id":id,"name":"Region","position":0});
    let option = serde_json::json!({"id":id,"value":"North","fieldId":id,"position":0});
    let field_input = serde_json::json!({"name":"Region","position":0});
    let option_input = serde_json::json!({"value":"North","fieldId":id,"position":0});
    for (group, command, http_method, endpoint, input, wire, response) in [
        (
            "custom-field",
            "list",
            "GET",
            "/api/tags/v1/fields".to_owned(),
            None,
            None,
            serde_json::json!([field.clone()]),
        ),
        (
            "custom-field",
            "create",
            "POST",
            "/api/tags/v1/fields".to_owned(),
            Some(field_input.clone()),
            Some(field_input.clone()),
            field.clone(),
        ),
        (
            "custom-field",
            "replace",
            "PUT",
            format!("/api/tags/v1/fields/{id}"),
            Some(field_input.clone()),
            Some(field.clone()),
            field.clone(),
        ),
        (
            "custom-field",
            "delete",
            "DELETE",
            format!("/api/tags/v1/fields/{id}"),
            None,
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        (
            "custom-option",
            "list",
            "GET",
            "/api/tags/v1/options".to_owned(),
            None,
            None,
            serde_json::json!([option.clone()]),
        ),
        (
            "custom-option",
            "create",
            "POST",
            "/api/tags/v1/options".to_owned(),
            Some(option_input.clone()),
            Some(option_input.clone()),
            option.clone(),
        ),
        (
            "custom-option",
            "create-batch",
            "POST",
            "/api/tags/v1/options/batch".to_owned(),
            Some(serde_json::json!([option_input.clone()])),
            Some(serde_json::json!({"options":[option_input.clone()]})),
            serde_json::json!([option.clone()]),
        ),
        (
            "custom-option",
            "replace",
            "PUT",
            format!("/api/tags/v1/options/{id}"),
            Some(option_input.clone()),
            Some(option.clone()),
            option.clone(),
        ),
        (
            "custom-option",
            "delete",
            "DELETE",
            format!("/api/tags/v1/options/{id}"),
            None,
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if let Some(body) = wire {
            mock = mock.and(body_json(body));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(response.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.json");
        if let Some(body) = &input {
            std::fs::write(&file, serde_json::to_vec(body).unwrap()).unwrap();
        }
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            group,
            command,
        ];
        if command == "replace" || command == "delete" {
            args.push(&id_text);
        }
        if input.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            response,
            "{group} {command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
async fn activity_read_delete_and_duplicate_commands_match_the_contract() {
    let id = Uuid::from_u128(10);
    let id_text = id.to_string();
    let group =
        serde_json::json!({"id":id,"position":0,"name":"Scope 1","description":"Direct emissions"});
    let category = serde_json::json!({"id":id,"name":"Fuel","description":"Fuel use","inclusionCriteria":"Included","exclusionCriteria":"Excluded","activityCategoryType":"STATIONARY_COMBUSTION","activityGroupId":id,"position":0,"isIncluded":true,"isDefault":false,"ghgScopeType":"SCOPE_1","ghg_protocol_reference":"Scope 1","iso_14064_reference":"6.3.1"});
    let mut counted = category.clone();
    counted["countMeasurements"] = serde_json::json!(4);
    counted["countActiveMeasurements"] = serde_json::json!(3);
    counted["countDraftMeasurements"] = serde_json::json!(1);
    for (group_name, command, http_method, endpoint, payload) in [
        (
            "activity-category",
            "list",
            "GET",
            ACTIVITY_CATEGORIES_PATH.to_owned(),
            serde_json::json!([counted]),
        ),
        (
            "activity-category",
            "duplicate",
            "POST",
            format!("{ACTIVITY_CATEGORIES_PATH}/{id}/duplicate"),
            category,
        ),
        (
            "activity-category",
            "delete",
            "DELETE",
            format!("{ACTIVITY_CATEGORIES_PATH}/{id}"),
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        (
            "activity-group",
            "list",
            "GET",
            ACTIVITY_GROUPS_PATH.to_owned(),
            serde_json::json!([group]),
        ),
        (
            "activity-group",
            "delete",
            "DELETE",
            format!("{ACTIVITY_GROUPS_PATH}/{id}"),
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
    ] {
        let server = mock_server().await;
        Mock::given(method(http_method))
            .and(path(&endpoint))
            .and(wiremock::matchers::header(
                "x-cad-company-id",
                COMPANY_ID.to_string(),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            group_name,
            command,
        ];
        if command != "list" {
            args.push(&id_text);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{group_name} {command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
async fn activity_group_update_sends_matching_path_and_body_ids() {
    let server = mock_server().await;
    let id = Uuid::from_u128(10);
    let endpoint = format!("{ACTIVITY_GROUPS_PATH}/{id}");
    let input = serde_json::json!({"position":0,"name":"Scope 1","description":"Direct emissions"});
    let response =
        serde_json::json!({"id":id,"position":0,"name":"Scope 1","description":"Direct emissions"});
    Mock::given(method("PUT"))
        .and(path(&endpoint))
        .and(body_json(response.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(response.clone()))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("group.json");
    std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "activity-group",
            "update",
            &id.to_string(),
            "--input",
            file.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
        response
    );
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}"), format!("PUT {endpoint}")]
    );
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers every unit and uncertainty API route.
async fn unit_and_uncertainty_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(61);
    let id_text = id.to_string();
    let unit = serde_json::json!({"id":id,"name":"kg","sequence":0.5,"visible":true,"unitClassId":id,"companyId":null,"compoundReference":null});
    let input = serde_json::json!({"name":"kg","sequence":0.5,"visible":true});
    let wire = serde_json::json!({"id":id,"name":"kg","sequence":0.5,"visible":true});
    let class = serde_json::json!({"id":id,"name":"Weight","sequence":1.0,"slug":"WEIGHT"});
    let uncertainty = serde_json::json!({"id":id,"name":"Estimated","lowerBoundPercentage":-10,"upperBoundPercentage":10,"lnSqGsd":0.5,"field":"volume","modelType":"MEASUREMENT"});
    for (group, command, http_method, endpoint, body, payload) in [
        (
            "unit",
            "list",
            "GET",
            "/api/units/v1/units".to_owned(),
            None,
            serde_json::json!([unit.clone()]),
        ),
        (
            "unit",
            "get",
            "GET",
            format!("/api/units/v1/units/{id}"),
            None,
            unit.clone(),
        ),
        (
            "unit",
            "create",
            "POST",
            "/api/units/v1/units".to_owned(),
            Some(input.clone()),
            unit.clone(),
        ),
        (
            "unit",
            "update",
            "PUT",
            format!("/api/units/v1/units/{id}"),
            Some(wire.clone()),
            unit.clone(),
        ),
        (
            "unit",
            "delete",
            "DELETE",
            format!("/api/units/v1/units/{id}"),
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        (
            "unit-class",
            "list",
            "GET",
            "/api/units/v1/unit-classes".to_owned(),
            None,
            serde_json::json!([class]),
        ),
        (
            "uncertainty",
            "list",
            "GET",
            "/api/uncertainties/v1/uncertainties".to_owned(),
            None,
            serde_json::json!([uncertainty]),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if command == "list" && group == "unit" {
            mock = mock.and(wiremock::matchers::query_param("name_equals", "kg"));
        }
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("unit.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            group,
            command,
        ];
        if ["get", "update", "delete"].contains(&command) {
            args.push(&id_text);
        }
        if body.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if group == "unit" && command == "list" {
            args.extend(["--name-equals", "kg"]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{group} {command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers the complete reporting-period HTTP contract.
async fn reporting_period_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(81);
    let id_text = id.to_string();
    let period = serde_json::json!({"id":id,"description":"Fiscal year","shortName":"FY26","startDate":"2026-01-01","endDate":"2026-12-31","isLocked":false});
    let input = serde_json::json!({"description":"Fiscal year","shortName":"FY26","startDate":"2026-01-01","endDate":"2026-12-31","isLocked":false});
    let duplicate = serde_json::json!({"description":"Fiscal year","shortName":"FY26","startDate":"2026-01-01","endDate":"2026-12-31","isLocked":false,"duplicatedReportingPeriodId":id,"duplicateEntries":true,"duplicateNotes":false,"duplicateAttachments":true});
    let status = serde_json::json!({"id":id,"origReportingPeriodId":id,"newReportingPeriodId":null,"countMeasurementsTotal":5,"countMeasurementsDone":2,"progress":0.4,"sharedTaskStatus":"ONGOING","sharedTaskStatusUpdatedOn":"2026-01-01T00:00:00Z"});
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            REPORTING_PERIODS_PATH.to_owned(),
            None,
            serde_json::json!([period.clone()]),
        ),
        (
            "get",
            "GET",
            format!("{REPORTING_PERIODS_PATH}/{id}"),
            None,
            period.clone(),
        ),
        (
            "details",
            "GET",
            format!("{REPORTING_PERIODS_PATH}/{id}/details"),
            None,
            serde_json::json!({"countMeasurements":3,"totalEmissionsInKg":null}),
        ),
        (
            "create",
            "POST",
            REPORTING_PERIODS_PATH.to_owned(),
            Some(input.clone()),
            period.clone(),
        ),
        (
            "update",
            "PUT",
            format!("{REPORTING_PERIODS_PATH}/{id}"),
            Some(period.clone()),
            period.clone(),
        ),
        (
            "delete",
            "DELETE",
            format!("{REPORTING_PERIODS_PATH}/{id}"),
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        (
            "duplicate",
            "POST",
            format!("{REPORTING_PERIODS_PATH}/duplicate"),
            Some(duplicate.clone()),
            status.clone(),
        ),
        (
            "duplication-status",
            "GET",
            format!("/api/reporting-periods/v1/duplication-status/{id}"),
            None,
            status.clone(),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("period.json");
        let input_value = if command == "duplicate" {
            &duplicate
        } else {
            &input
        };
        std::fs::write(&file, serde_json::to_vec(input_value).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            "reporting-period",
            command,
        ];
        if ["get", "details", "update", "delete", "duplication-status"].contains(&command) {
            args.push(&id_text);
        }
        if body.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers the organizational-unit API contract.
async fn organizational_unit_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(91);
    let id_text = id.to_string();
    let unit = serde_json::json!({"id":id,"name":"Operations","position":0,"parentId":id});
    let input = serde_json::json!({"name":"Operations","position":0,"parentId":id});
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            ORGANIZATIONAL_UNITS_PATH.to_owned(),
            None,
            serde_json::json!([unit.clone()]),
        ),
        (
            "get",
            "GET",
            format!("{ORGANIZATIONAL_UNITS_PATH}/{id}"),
            None,
            unit.clone(),
        ),
        (
            "create",
            "POST",
            ORGANIZATIONAL_UNITS_PATH.to_owned(),
            Some(input.clone()),
            unit.clone(),
        ),
        (
            "update",
            "PUT",
            format!("{ORGANIZATIONAL_UNITS_PATH}/{id}"),
            Some(unit.clone()),
            unit.clone(),
        ),
        (
            "delete",
            "DELETE",
            format!("{ORGANIZATIONAL_UNITS_PATH}/{id}"),
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        (
            "count-entries",
            "GET",
            format!("{ORGANIZATIONAL_UNITS_PATH}/{id}/count-entries"),
            None,
            serde_json::json!({"count":3}),
        ),
        (
            "duplicate",
            "POST",
            format!("{ORGANIZATIONAL_UNITS_PATH}/{id}/duplicate"),
            None,
            serde_json::json!([unit.clone()]),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if command == "duplicate" {
            mock = mock.and(wiremock::matchers::query_param("include_children", "true"));
        }
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("unit.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            "organizational-unit",
            command,
        ];
        if !["list", "create"].contains(&command) {
            args.push(&id_text);
        }
        if body.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if command == "duplicate" {
            args.push("--include-children");
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers the simulation endpoints and result paging.
async fn simulation_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(101);
    let id_text = id.to_string();
    let simulation = serde_json::json!({"id":id,"description":"Plan","reportingPeriodId":id,"startYear":2025,"endYear":2030,"position":0});
    let input = serde_json::json!({"description":"Plan","reportingPeriodId":id,"startYear":2025,"endYear":2030,"position":0});
    let status = serde_json::json!({"msg":"running","taskId":"task-1","taskStatus":"STARTED"});
    let results = serde_json::json!({"total":1,"items":[{"id":id,"simulationId":id,"actionId":null,"activityCategoryId":id,"activityGroupId":id,"organizationUnitId":null,"year":2030,"valueCo2eq":42.0}],"page":2,"limit":100});
    let root = "/api/simulations/v1/simulations";
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            root.to_owned(),
            None,
            serde_json::json!([simulation.clone()]),
        ),
        (
            "get",
            "GET",
            format!("{root}/{id}"),
            None,
            simulation.clone(),
        ),
        (
            "update",
            "PUT",
            format!("{root}/{id}"),
            Some(simulation.clone()),
            simulation.clone(),
        ),
        (
            "delete",
            "DELETE",
            format!("{root}/{id}"),
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
        ("status", "GET", format!("{root}/{id}/status"), None, status),
        (
            "results",
            "GET",
            format!("{root}/{id}/results"),
            None,
            results,
        ),
        (
            "calculate",
            "PUT",
            format!("{root}/{id}/calculate"),
            None,
            serde_json::json!({"message":"queued"}),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if command == "results" {
            mock = mock
                .and(wiremock::matchers::query_param("page", "2"))
                .and(wiremock::matchers::query_param("limit", "100"));
        }
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("simulation.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            "simulation",
            command,
        ];
        if command != "list" {
            args.push(&id_text);
        }
        if body.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if command == "results" {
            args.extend(["--page", "2", "--limit", "100"]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Verifies the related simulation-resource routes together.
async fn simulation_resources_follow_the_wire_contract() {
    let id = Uuid::from_u128(102);
    let id_text = id.to_string();
    let group = serde_json::json!({"id":id,"simulationId":id,"description":"Group","position":0});
    let action = serde_json::json!({"id":id,"groupId":id,"description":"Action","isActive":true,"startYear":2025,"endYear":2030,"organizationUnitId":id,"activityCategoryId":null,"position":0});
    let manipulation = serde_json::json!({"id":id,"description":"Change","actionId":id,"startYear":2025,"endYear":2030,"value":1.5,"manipulationType":"ABSOLUTE_CHANGE_PER_YEAR","organizationUnitId":id,"activityCategoryId":null,"position":0});
    for (group_name, resource, item) in [
        ("simulation-group", "groups", group.clone()),
        ("simulation-action", "actions", action.clone()),
        (
            "simulation-manipulation",
            "manipulations",
            manipulation.clone(),
        ),
    ] {
        let mut input = item.clone();
        input.as_object_mut().unwrap().remove("id");
        for command in ["list", "get", "create", "update", "delete", "set-status"] {
            let server = mock_server().await;
            let root = format!("/api/simulations/v1/{resource}");
            let endpoint = match command {
                "list" | "create" => root.clone(),
                "set-status" => format!("{root}/{id}/status"),
                _ => format!("{root}/{id}"),
            };
            let http_method = match command {
                "list" | "get" => "GET",
                "create" => "POST",
                "update" => "PUT",
                "delete" => "DELETE",
                _ => "PATCH",
            };
            let status_result = match group_name {
                "simulation-group" => {
                    serde_json::json!({"group":group,"actions":[action],"manipulations":[manipulation]})
                }
                "simulation-action" => {
                    serde_json::json!({"action":action,"manipulations":[manipulation]})
                }
                _ => manipulation.clone(),
            };
            let payload = match command {
                "list" => serde_json::json!([item]),
                "delete" => serde_json::json!({"id":id,"msg":"deleted"}),
                "set-status" => status_result,
                _ => item.clone(),
            };
            let expected_body = match command {
                "create" => Some(input.clone()),
                "update" => Some(item.clone()),
                "set-status" => Some(serde_json::json!({"status":"ACTIVE"})),
                _ => None,
            };
            let mut mock = Mock::given(method(http_method)).and(path(&endpoint)).and(
                wiremock::matchers::header("x-cad-company-id", COMPANY_ID.to_string()),
            );
            if command == "list" {
                mock = mock.and(wiremock::matchers::query_param(
                    "simulationId_equals",
                    id_text.as_str(),
                ));
                if group_name != "simulation-group" {
                    mock = mock.and(wiremock::matchers::query_param(
                        "groupId_equals",
                        id_text.as_str(),
                    ));
                }
                if group_name == "simulation-manipulation" {
                    mock = mock.and(wiremock::matchers::query_param(
                        "actionId_equals",
                        id_text.as_str(),
                    ));
                }
            }
            if let Some(body) = expected_body {
                mock = mock.and(body_json(body));
            }
            mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
                .expect(1)
                .mount(&server)
                .await;
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("input.json");
            std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
            let uri = server.uri();
            let mut args = vec![
                "cad-cli",
                "--server-url",
                &uri,
                "--allow-insecure-http",
                "--output",
                "json",
                "--yes",
                group_name,
                command,
            ];
            if !["list", "create"].contains(&command) {
                args.push(&id_text);
            }
            if ["create", "update"].contains(&command) {
                args.extend(["--input", file.to_str().unwrap()]);
            }
            if command == "list" {
                args.extend(["--simulation-id", &id_text]);
                if group_name != "simulation-group" {
                    args.extend(["--group-id", &id_text]);
                }
                if group_name == "simulation-manipulation" {
                    args.extend(["--action-id", &id_text]);
                }
            }
            if command == "set-status" {
                args.push("active");
            }
            let terminal = FakeTerminal::default();
            run_cli(&args, &credentials(), &terminal).await.unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
                payload,
                "{group_name} {command}"
            );
            assert_eq!(
                request_paths(&server).await,
                [
                    format!("GET {IDENTITY_PATH}"),
                    format!("{http_method} {endpoint}")
                ]
            );
        }
    }
}

#[tokio::test]
async fn simulation_action_templates_return_typed_template_collections() {
    let server = mock_server().await;
    let endpoint = "/api/simulations/v1/actions/templates";
    let payload = serde_json::json!({"actions":[],"manipulations":[]});
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "simulation-action",
            "templates",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
        payload
    );
}

#[tokio::test]
async fn simulation_deleted_status_requires_confirmation() {
    let server = mock_server().await;
    let terminal = FakeTerminal::default();
    let result = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "simulation-action",
            "set-status",
            &Uuid::nil().to_string(),
            "deleted",
        ],
        &credentials(),
        &terminal,
    )
    .await;
    assert!(matches!(result, Err(CliError::Input(_))));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")]
    );
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers the complete business-metrics HTTP contract.
async fn business_metric_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(111);
    let id_text = id.to_string();
    let metric =
        serde_json::json!({"id":id,"name":"Revenue","unitId":null,"hasBusinessMetricValues":true});
    let metric_input = serde_json::json!({"name":"Revenue","unitId":null});
    let metric_wire = serde_json::json!({"id":id,"name":"Revenue","unitId":null});
    let value = serde_json::json!({"id":id,"startDate":"2026-01-01","endDate":"2026-12-31","showAsRange":true,"dateGranularity":"YEAR","businessMetricId":id,"reportingPeriodId":id,"organizationalUnitId":id,"value":42.0,"description":"Total"});
    let mut value_input = value.clone();
    value_input.as_object_mut().unwrap().remove("id");
    for (group, root, item, input, update_body, commands) in [
        (
            "business-metric",
            "/api/business-metrics/v1/business-metrics",
            metric.clone(),
            metric_input,
            metric_wire,
            vec!["list", "get", "create", "update", "delete"],
        ),
        (
            "business-metric-value",
            "/api/business-metrics/v1/business-metric-values",
            value.clone(),
            value_input,
            value.clone(),
            vec![
                "list",
                "get",
                "create",
                "update",
                "delete",
                "duplicate",
                "set-status",
            ],
        ),
    ] {
        for command in commands {
            let server = mock_server().await;
            let endpoint = match command {
                "list" | "create" => root.to_owned(),
                "duplicate" => format!("{root}/{id}/duplicate"),
                "set-status" => format!("{root}/{id}/status"),
                _ => format!("{root}/{id}"),
            };
            let http_method = match command {
                "list" | "get" => "GET",
                "create" | "duplicate" => "POST",
                "update" | "set-status" => "PUT",
                _ => "DELETE",
            };
            let payload = match command {
                "list" if group == "business-metric-value" => {
                    serde_json::json!({"total":1,"items":[item.clone()],"page":2,"limit":100})
                }
                "list" => serde_json::json!([item.clone()]),
                "delete" => serde_json::json!({"id":id,"msg":"deleted"}),
                _ => item.clone(),
            };
            let expected = match command {
                "create" => Some(input.clone()),
                "update" => Some(update_body.clone()),
                "set-status" => Some(serde_json::json!({"status":"ACTIVE"})),
                _ => None,
            };
            let mut mock = Mock::given(method(http_method)).and(path(&endpoint)).and(
                wiremock::matchers::header("x-cad-company-id", COMPANY_ID.to_string()),
            );
            if command == "list" && group == "business-metric-value" {
                mock = mock
                    .and(wiremock::matchers::query_param("page", "2"))
                    .and(wiremock::matchers::query_param("limit", "100"))
                    .and(wiremock::matchers::query_param("order", "name"));
            }
            if let Some(expected) = expected {
                mock = mock.and(body_json(expected));
            }
            mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
                .expect(1)
                .mount(&server)
                .await;
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("input.json");
            std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
            let uri = server.uri();
            let mut args = vec![
                "cad-cli",
                "--server-url",
                &uri,
                "--allow-insecure-http",
                "--output",
                "json",
                "--yes",
                group,
                command,
            ];
            if !["list", "create"].contains(&command) {
                args.push(&id_text);
            }
            if ["create", "update"].contains(&command) {
                args.extend(["--input", file.to_str().unwrap()]);
            }
            if command == "list" && group == "business-metric-value" {
                args.extend(["--page", "2", "--limit", "100", "--order", "name"]);
            }
            if command == "set-status" {
                args.push("active");
            }
            let terminal = FakeTerminal::default();
            run_cli(&args, &credentials(), &terminal).await.unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
                payload,
                "{group} {command}"
            );
            assert_eq!(
                request_paths(&server).await,
                [
                    format!("GET {IDENTITY_PATH}"),
                    format!("{http_method} {endpoint}")
                ]
            );
        }
    }
}

#[tokio::test]
async fn business_metric_value_deleted_status_requires_confirmation() {
    let server = mock_server().await;
    let terminal = FakeTerminal::default();
    let result = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "business-metric-value",
            "set-status",
            &Uuid::nil().to_string(),
            "deleted",
        ],
        &credentials(),
        &terminal,
    )
    .await;
    assert!(matches!(result, Err(CliError::Input(_))));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")]
    );
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Verifies the report request and response contracts.
async fn report_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(121);
    let id_text = id.to_string();
    let root = "/api/reports/v1/reports";
    let report = serde_json::json!({"id":id,"name":"Report","organizationalUnitId":id,"reportingPeriodId":id,"baseReportingPeriodId":id,"jsonVersion":1,"createdOn":"2026-01-01T00:00:00Z","creatorFirstName":null,"creatorLastName":null,"reportStatus":"DONE","snapshotId":null,"language":"EN_GB"});
    let mut progress = report.clone();
    progress["reportFileStatus"] = serde_json::json!("DONE");
    progress["doneReportFiles"] = serde_json::json!(1);
    progress["failedReportFiles"] = serde_json::json!(0);
    progress["countReportFiles"] = serde_json::json!(1);
    let create = serde_json::json!({"name":"Report","organizationalUnitId":id,"reportingPeriodId":id,"baseReportingPeriodId":id,"reportType":"GHG_PROTOCOL"});
    let create_wire = serde_json::json!({"name":"Report","organizationalUnitId":id,"reportingPeriodId":id,"baseReportingPeriodId":id,"reportType":"GHG_PROTOCOL","language":"EN_GB"});
    let update = serde_json::json!({"name":"Report","organizationalUnitId":id,"reportingPeriodId":id,"baseReportingPeriodId":id});
    let mut update_wire = update.clone();
    update_wire["id"] = serde_json::json!(id);
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            root.to_owned(),
            None,
            serde_json::json!([progress.clone()]),
        ),
        ("get", "GET", format!("{root}/{id}"), None, progress.clone()),
        (
            "create",
            "POST",
            root.to_owned(),
            Some(create_wire),
            report.clone(),
        ),
        (
            "update",
            "PUT",
            format!("{root}/{id}"),
            Some(update_wire),
            report.clone(),
        ),
        (
            "delete",
            "DELETE",
            format!("{root}/{id}"),
            None,
            serde_json::json!({"id":id,"msg":"deleted"}),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("report.json");
        let input = if command == "create" {
            &create
        } else {
            &update
        };
        std::fs::write(&file, serde_json::to_vec(input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            "report",
            command,
        ];
        if !["list", "create"].contains(&command) {
            args.push(&id_text);
        }
        if body.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Covers the report catalogue and cursor export contracts.
async fn report_catalog_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(122);
    let id_text = id.to_string();
    let disclosure = serde_json::json!({"id":id,"slug":"REPORTING_CONTEXT","question":"Question","tooltip":"Help","defaultResponse":"Default","position":0.0});
    let response = serde_json::json!({"id":id,"response":"Answer","disclosureId":id,"isDefaultResponse":false});
    let file = serde_json::json!({"id":id,"reportId":id,"reportStatus":"DONE","reportType":"GHG_PROTOCOL","fileType":"PDF"});
    let template = serde_json::json!({"id":id,"name":"Template","reportType":"GHG_PROTOCOL","reportFileType":"PDF","companyId":null});
    let theme = serde_json::json!({"id":id,"backgroundColor":"#ffffff","hasFrontCover":true,"hasBackCover":false,"title":"Report","image":null});
    let theme_input = serde_json::json!({"backgroundColor":"#ffffff","hasFrontCover":true,"hasBackCover":false,"title":"Report","image":null});
    let url = serde_json::json!({"id":id,"url":"https://storage.example/file?sig=secret"});
    let export_input = serde_json::json!({"limit":50});
    let export_wire = serde_json::json!({"organizationalUnitId":null,"reportingPeriodId":null,"activityCategoryId":null,"measurementIds":[],"cursor":null,"limit":50});
    let export = serde_json::json!({"total":1,"items":[{"id":id,"description":"Fuel","startDate":"2026-01-01","endDate":"2026-12-31","volume":3.0,"someAdditionalColumn":"preserved"}],"nextCursor":"next"});
    for (group, command, http_method, endpoint, input, wire, payload) in [
        (
            "disclosure",
            "list",
            "GET",
            "/api/reports/v1/disclosures".to_owned(),
            None,
            None,
            serde_json::json!([disclosure]),
        ),
        (
            "disclosure-response",
            "list",
            "GET",
            "/api/reports/v1/disclosure-responses".to_owned(),
            None,
            None,
            serde_json::json!([response.clone()]),
        ),
        (
            "disclosure-response",
            "get",
            "GET",
            format!("/api/reports/v1/disclosure-responses/{id}"),
            None,
            None,
            response.clone(),
        ),
        (
            "disclosure-response",
            "update",
            "PUT",
            format!("/api/reports/v1/disclosure-responses/{id}"),
            Some(serde_json::json!({"response":"Answer"})),
            Some(serde_json::json!({"id":id,"response":"Answer"})),
            response.clone(),
        ),
        (
            "report-file",
            "list",
            "GET",
            "/api/reports/v1/report-files".to_owned(),
            None,
            None,
            serde_json::json!([file]),
        ),
        (
            "report-file",
            "presigned-url",
            "GET",
            format!("/api/reports/v1/report-files/{id}/presigned-url"),
            None,
            None,
            url.clone(),
        ),
        (
            "report",
            "presigned-url",
            "GET",
            format!("/api/reports/v1/reports/{id}/presigned-url"),
            None,
            None,
            url.clone(),
        ),
        (
            "report-template",
            "list",
            "GET",
            "/api/reports/v1/report-templates".to_owned(),
            None,
            None,
            serde_json::json!([template]),
        ),
        (
            "report-theme",
            "list",
            "GET",
            "/api/reports/v1/themes".to_owned(),
            None,
            None,
            serde_json::json!([theme.clone()]),
        ),
        (
            "report-theme",
            "update",
            "PUT",
            format!("/api/reports/v1/themes/{id}"),
            Some(theme_input.clone()),
            Some(theme_input),
            theme.clone(),
        ),
        (
            "inventory-export",
            "list",
            "POST",
            "/api/reports/v2/inventory-export".to_owned(),
            Some(export_input),
            Some(export_wire),
            export,
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if group == "report-file" && command == "list" {
            mock = mock.and(wiremock::matchers::query_param(
                "reportId",
                id_text.as_str(),
            ));
        }
        if group == "report" {
            mock = mock
                .and(wiremock::matchers::query_param(
                    "reportType",
                    "GHG_PROTOCOL",
                ))
                .and(wiremock::matchers::query_param("fileType", "PDF"));
        }
        if let Some(wire) = wire {
            mock = mock.and(body_json(wire));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.json");
        if let Some(input) = &input {
            std::fs::write(&file, serde_json::to_vec(input).unwrap()).unwrap();
        }
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            group,
            command,
        ];
        if command == "get"
            || command == "update"
            || command == "presigned-url"
            || group == "report-file"
        {
            args.push(&id_text);
        }
        if input.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if group == "report" {
            args.extend(["--report-type", "GHG_PROTOCOL", "--file-type", "PDF"]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{group} {command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // Verifies import v2 request and response shapes.
async fn import_record_commands_follow_the_wire_contract() {
    let id = Uuid::from_u128(131);
    let id_text = id.to_string();
    let root = "/api/imports/v2/imports";
    let counts = serde_json::json!({"countFileTotal":1,"countFileReady":1,"countFileFailed":0,"countFileCompleted":0,"countMeasurementsImported":null,"countMeasurementsTotal":null});
    let mut import = serde_json::json!({"id":id,"factorMapping":"AI_DOCUMENT_SCREENING","stage":"FILE_UPLOADED","createdAt":"2026-01-01T00:00:00Z","createdByUserId":null,"createdByUserFullName":null,"context":null,"activityCategoryIds":[],"reportingPeriodIds":[],"selectedSheetName":null,"selectedRange":null,"files":[{"documentId":id,"fileName":"input.xlsx","mimetype":null,"contentLength":100,"processingStatus":"READY"}]});
    import
        .as_object_mut()
        .unwrap()
        .extend(counts.as_object().unwrap().clone());
    let mut summary = serde_json::json!({"id":id,"factorMapping":"AI_DOCUMENT_SCREENING","stage":"FILE_UPLOADED","activityCategoryIds":[],"reportingPeriodIds":[],"canDownload":true,"documentId":id,"createdAt":"2026-01-01T00:00:00Z","createdByUserId":null,"createdByUserFullName":null});
    summary
        .as_object_mut()
        .unwrap()
        .extend(counts.as_object().unwrap().clone());
    let status = serde_json::json!({"id":id,"stage":"FILE_UPLOADED","countMeasurementsExpected":0,"countMeasurementsFailed":0,"countMeasurementsDone":0,"timeElapsedInSeconds":0,"timeRemainingInSeconds":0,"progress":null,"countFileTotal":1,"countFileReady":1,"countFileFailed":0,"countFileCompleted":0,"files":[]});
    let create = serde_json::json!({"factorMapping":"AI_DOCUMENT_SCREENING","documentIds":[]});
    let create_wire = serde_json::json!({"factorMapping":"AI_DOCUMENT_SCREENING","documentIds":[],"activityCategoryIds":[],"reportingPeriodIds":[],"context":null,"requestItemId":null});
    let patch = serde_json::json!({"context":null});
    for (command, http_method, endpoint, input, wire, payload) in [
        (
            "list",
            "GET",
            root.to_owned(),
            None,
            None,
            serde_json::json!({"total":1,"page":2,"limit":100,"items":[summary]}),
        ),
        (
            "get",
            "GET",
            format!("{root}/{id}"),
            None,
            None,
            import.clone(),
        ),
        (
            "status",
            "GET",
            format!("{root}/{id}/status"),
            None,
            None,
            status,
        ),
        (
            "create",
            "POST",
            root.to_owned(),
            Some(create),
            Some(create_wire),
            import.clone(),
        ),
        (
            "update",
            "PATCH",
            format!("{root}/{id}"),
            Some(patch.clone()),
            Some(patch),
            import.clone(),
        ),
    ] {
        let server = mock_server().await;
        let mut mock =
            Mock::given(method(http_method))
                .and(path(&endpoint))
                .and(wiremock::matchers::header(
                    "x-cad-company-id",
                    COMPANY_ID.to_string(),
                ));
        if command == "list" {
            mock = mock
                .and(wiremock::matchers::query_param("page", "2"))
                .and(wiremock::matchers::query_param("limit", "100"))
                .and(wiremock::matchers::query_param("order", "createdAt"));
        }
        if let Some(wire) = wire {
            mock = mock.and(body_json(wire));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.json");
        if let Some(input) = &input {
            std::fs::write(&file, serde_json::to_vec(input).unwrap()).unwrap();
        }
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "import",
            command,
        ];
        if ["get", "status", "update"].contains(&command) {
            args.push(&id_text);
        }
        if input.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if command == "list" {
            args.extend(["--page", "2", "--limit", "100", "--order", "createdAt"]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload,
            "{command}"
        );
        assert_eq!(
            request_paths(&server).await,
            [
                format!("GET {IDENTITY_PATH}"),
                format!("{http_method} {endpoint}")
            ]
        );
    }
}

#[tokio::test]
async fn import_sheet_mapping_commands_follow_wire_contract() {
    let id = Uuid::from_u128(132);
    let id_text = id.to_string();
    let root = format!("/api/imports/v1/imports/{id}");
    let sheet = serde_json::json!({"id":id,"importId":id,"isUsed":true,"sheetName":"Data","range":"A1:D20","maxRange":null});
    for (command, http_method, endpoint, wire, payload) in [
        (
            "list",
            "GET",
            format!("{root}/sheet-mappings"),
            None,
            serde_json::json!([sheet.clone()]),
        ),
        (
            "activate",
            "POST",
            format!("{root}/sheet-mappings/activate"),
            Some(serde_json::json!({"sheetMappingId":id})),
            sheet.clone(),
        ),
        (
            "update",
            "PATCH",
            format!("{root}/sheet-mapping/{id}"),
            Some(serde_json::json!({"range":"A1:D20"})),
            sheet.clone(),
        ),
    ] {
        let server = mock_server().await;
        let mut mock = Mock::given(method(http_method)).and(path(&endpoint));
        if let Some(body) = &wire {
            mock = mock.and(body_json(body.clone()));
        }
        mock.respond_with(ResponseTemplate::new(200).set_body_json(payload.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("range.json");
        std::fs::write(&file, b"{\"range\":\"A1:D20\"}").unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "import-sheet-mapping",
            command,
            &id_text,
        ];
        if command != "list" {
            args.push(&id_text);
        }
        if command == "update" {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload
        );
    }
}

#[tokio::test]
async fn import_processing_commands_send_the_documented_requests() {
    let id = Uuid::from_u128(133);
    let id_text = id.to_string();
    let root = format!("/api/imports/v1/imports/{id}");
    let link = serde_json::json!({"measurementIds":[id],"documentId":null});
    let finalize = serde_json::json!({"attachImportFile":true,"selection":null});
    for (command, suffix, input, payload) in [
        ("create-draft", "create-draft", None, None),
        (
            "link-measurements",
            "link-measurements",
            Some(link),
            Some(serde_json::json!({"msg":"linked"})),
        ),
        ("finalize", "finalize", Some(finalize), None),
    ] {
        let server = mock_server().await;
        let endpoint = format!("{root}/{suffix}");
        let mut mock = Mock::given(method("POST")).and(path(&endpoint));
        if let Some(body) = &input {
            mock = mock.and(body_json(body.clone()));
        }
        let template = if let Some(payload) = &payload {
            ResponseTemplate::new(200).set_body_json(payload.clone())
        } else {
            ResponseTemplate::new(204)
        };
        mock.respond_with(template).expect(1).mount(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.json");
        if let Some(input) = &input {
            std::fs::write(&file, serde_json::to_vec(input).unwrap()).unwrap();
        }
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "--yes",
            "import",
            command,
            &id_text,
        ];
        if input.is_some() {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload.unwrap_or(serde_json::Value::Null)
        );
    }
}

#[tokio::test]
async fn import_column_mapping_commands_follow_wire_contract() {
    let id = Uuid::from_u128(134);
    let id_text = id.to_string();
    let root = format!("/api/imports/v1/imports/{id}/column-mappings");
    let mapping = serde_json::json!({"originalColumnName":"Amount","mappedColumnName":"volumeOrConsumption","valueMappingType":null});
    let input = serde_json::json!({"columnMappings":[mapping.clone()]});
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            root.clone(),
            None,
            Some(serde_json::json!([mapping.clone()])),
        ),
        (
            "available",
            "GET",
            format!("{root}/available-columns"),
            None,
            Some(serde_json::json!({"columns":[{"name":"volumeOrConsumption","required":true}]})),
        ),
        (
            "update",
            "POST",
            root.clone(),
            Some(input.clone()),
            Some(serde_json::json!([mapping.clone()])),
        ),
        ("initialize", "POST", format!("{root}/init"), None, None),
    ] {
        let server = mock_server().await;
        let mut mock = Mock::given(method(http_method)).and(path(&endpoint));
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        let template = if let Some(payload) = &payload {
            ResponseTemplate::new(200).set_body_json(payload.clone())
        } else {
            ResponseTemplate::new(204)
        };
        mock.respond_with(template).expect(1).mount(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("columns.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "import-column-mapping",
            command,
            &id_text,
        ];
        if command == "update" {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload.unwrap_or(serde_json::Value::Null)
        );
    }
}

#[tokio::test]
async fn import_value_mapping_commands_follow_wire_contract() {
    let id = Uuid::from_u128(135);
    let id_text = id.to_string();
    let root = format!("/api/imports/v1/imports/{id}/value-mappings");
    let mapping = serde_json::json!({"id":id,"type":"UNIT","keys":["kg"],"values":["kilogram"],"source":"USER"});
    let input = serde_json::json!([{"id":id,"values":["kilogram"]}]);
    for (command, http_method, endpoint, body, payload) in [
        (
            "list",
            "GET",
            root.clone(),
            None,
            Some(serde_json::json!([mapping.clone()])),
        ),
        (
            "update",
            "PUT",
            root.clone(),
            Some(input.clone()),
            Some(serde_json::json!([mapping.clone()])),
        ),
        ("initialize", "POST", format!("{root}/init"), None, None),
        (
            "suggest",
            "POST",
            format!("{root}/{id}/ai-suggest"),
            None,
            Some(mapping.clone()),
        ),
    ] {
        let server = mock_server().await;
        let mut mock = Mock::given(method(http_method)).and(path(&endpoint));
        if let Some(body) = &body {
            mock = mock.and(body_json(body.clone()));
        }
        let template = if let Some(payload) = &payload {
            ResponseTemplate::new(200).set_body_json(payload.clone())
        } else {
            ResponseTemplate::new(204)
        };
        mock.respond_with(template).expect(1).mount(&server).await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("values.json");
        std::fs::write(&file, serde_json::to_vec(&input).unwrap()).unwrap();
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "import-value-mapping",
            command,
            &id_text,
        ];
        if command == "update" {
            args.extend(["--input", file.to_str().unwrap()]);
        }
        if command == "suggest" {
            args.push(&id_text);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload.unwrap_or(serde_json::Value::Null)
        );
    }
}

#[tokio::test]
async fn import_preview_and_ai_commands_follow_wire_contract() {
    let id = Uuid::from_u128(136);
    let id_text = id.to_string();
    let root = format!("/api/imports/v1/imports/{id}");
    let original = serde_json::json!({"range":"A1:B2","headers":["Amount"],"previewRowsHead":[{"Amount":4}],"previewRowsTail":[],"total":1,"dataTypes":{"Amount":"number"}});
    let mapped = serde_json::json!({"rows":[{"formulaType":"SINGLE","cells":{"volumeOrConsumption":{"data":4,"cellState":"REQUIRED"}}}],"total":1,"columns":["volumeOrConsumption"],"dataTypes":{"volumeOrConsumption":"number"}});
    let extraction = serde_json::json!({"id":id,"activityCategoryType":"CUSTOM","records":[{"value":4}],"annotations":[{"entryId":id,"boundingBoxes":[{"left":0.0,"top":0.0,"width":1.0,"height":1.0,"id":1,"page":1}],"fieldName":"value","confidence":0.9,"reason":"matched"}],"documentId":id});
    for (group, command, http_method, suffix, payload) in [
        (
            "import-preview",
            "original",
            "GET",
            "original-preview",
            Some(original),
        ),
        (
            "import-preview",
            "mapped",
            "GET",
            "mapped-preview",
            Some(mapped),
        ),
        (
            "import-preview",
            "validation-issues",
            "GET",
            "validation-issues",
            Some(serde_json::json!({"issues":{"volume":{"abc":"invalid"}}})),
        ),
        (
            "import-ai",
            "extraction",
            "GET",
            "ai-extraction",
            Some(extraction),
        ),
        (
            "import-ai",
            "entry-measurements",
            "GET",
            "ai-entry-measurements",
            Some(serde_json::json!([{"entryId":null,"measurementId":id,"documentId":id}])),
        ),
        (
            "import-ai",
            "initialize",
            "POST",
            "ai-extraction/init",
            None,
        ),
    ] {
        let server = mock_server().await;
        let endpoint = format!("{root}/{suffix}");
        let mut mock = Mock::given(method(http_method)).and(path(&endpoint));
        if command == "mapped" {
            mock = mock
                .and(wiremock::matchers::query_param("page", "2"))
                .and(wiremock::matchers::query_param("limit", "100"));
        }
        if command == "extraction" {
            mock = mock.and(wiremock::matchers::query_param(
                "documentId",
                id_text.as_str(),
            ));
        }
        let template = if let Some(payload) = &payload {
            ResponseTemplate::new(200).set_body_json(payload.clone())
        } else {
            ResponseTemplate::new(204)
        };
        mock.respond_with(template).expect(1).mount(&server).await;
        let uri = server.uri();
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            group,
            command,
            &id_text,
        ];
        if command == "mapped" {
            args.extend(["--page", "2", "--limit", "100"]);
        }
        if command == "extraction" {
            args.extend(["--document-id", &id_text]);
        }
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&terminal.stdout()).unwrap(),
            payload.unwrap_or(serde_json::Value::Null)
        );
    }
}

#[tokio::test]
async fn location_lookup_uses_search_query_and_returns_details() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path("/api/locations/v1/location-details"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"latitude":50.85,"longitude":4.35,"countryCode":"BE","label":"Brussels"})))
        .mount(&server).await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "location",
            "lookup",
            "Brussels, Belgium",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("location lookup succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests
        .iter()
        .find(|r| r.url.path() == "/api/locations/v1/location-details")
        .unwrap();
    assert!(
        request
            .url
            .query_pairs()
            .any(|(k, v)| k == "searchTerm" && v == "Brussels, Belgium")
    );
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["countryCode"], "BE");
}

#[tokio::test]
async fn product_update_uses_path_id_and_returns_product() {
    let server = mock_server().await;
    let id = Uuid::from_u128(42);
    let route = format!("/api/product-footprints/v1/products/{id}");
    Mock::given(method("PUT")).and(path(route.clone())).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":id,"label":"A","description":null,"grossOutput":null,"grossOutputUnitId":null,"price":null,"priceUnitId":null}))).mount(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("product.json");
    std::fs::write(&input, r#"{"label":"A","description":null,"grossOutput":null,"grossOutputUnitId":null,"price":null,"priceUnitId":null}"#).unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "product",
            "update",
            &id.to_string(),
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("product update succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(body["id"], id.to_string());
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["label"], "A");
}

#[tokio::test]
async fn product_allocation_patch_preserves_null_and_uses_measurement_id() {
    let server = mock_server().await;
    let id = Uuid::from_u128(43);
    let route = format!("/api/product-footprints/v1/inventory-lines/{id}");
    Mock::given(method("PATCH"))
        .and(path(route.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({"measurementId":id,"lifecycleStage":null,"allocationKeyId":null}),
        ))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("patch.json");
    std::fs::write(&input, r#"{"allocationKeyId":null}"#).unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "product-allocation",
            "patch",
            &id.to_string(),
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("allocation patch succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(body, serde_json::json!({"allocationKeyId":null}));
}

#[tokio::test]
async fn risk_unit_update_uses_path_id_in_wire_body() {
    let server = mock_server().await;
    let id = Uuid::from_u128(101);
    let org = Uuid::from_u128(102);
    let currency = Uuid::from_u128(103);
    let route = format!("/api/risks/v1/risk-units/{id}");
    let data = serde_json::json!({"id":id,"label":"Site","description":"","organizationalUnitId":org,"locationSource":"Brussels","revenueCurrencyId":currency,"revenueValue":12.0});
    Mock::given(method("PUT"))
        .and(path(route.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(data.clone()))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("risk.json");
    let mut body = data;
    body.as_object_mut().unwrap().remove("id");
    std::fs::write(&input, serde_json::to_vec(&body).unwrap()).unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "risk-unit",
            "update",
            &id.to_string(),
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("risk update succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(sent["id"], id.to_string());
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["id"], id.to_string());
}

#[tokio::test]
async fn risk_results_uses_both_required_filters() {
    let server = mock_server().await;
    let period = Uuid::from_u128(104);
    let unit = Uuid::from_u128(105);
    Mock::given(method("GET"))
        .and(path("/api/risks/v1/risk-results"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "risk-result",
            "list",
            "--reporting-period-id",
            &period.to_string(),
            "--risk-unit-id",
            &unit.to_string(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("risk results succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests
        .iter()
        .find(|r| r.url.path() == "/api/risks/v1/risk-results")
        .unwrap();
    let pairs: std::collections::BTreeMap<_, _> = request
        .url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    assert_eq!(pairs["reportingPeriodId_equals"], period.to_string());
    assert_eq!(pairs["riskUnitId_equals"], unit.to_string());
}

#[tokio::test]
async fn system_theme_update_uses_path_id_in_wire_body() {
    let server = mock_server().await;
    let id = Uuid::from_u128(106);
    let route = format!("/api/settings/v1/system-themes/{id}");
    let data = serde_json::json!({"id":id,"primaryColor":"#000000","textColor":"#ffffff","isLogoOnly":false,"contactEmail":"","supportUrl":"","faviconUrl":"","logo":null,"invertLogoColors":false});
    Mock::given(method("PUT"))
        .and(path(route.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(data))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("theme.json");
    std::fs::write(
        &input,
        r##"{"primaryColor":"#000000","textColor":"#ffffff","isLogoOnly":false,"logo":null}"##,
    )
    .unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "system-theme",
            "update",
            &id.to_string(),
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("theme update succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(sent["id"], id.to_string());
    assert!(sent["logo"].is_null());
    assert!(sent.get("invertLogoColors").is_none());
}

#[tokio::test]
async fn comment_read_record_maps_no_content_to_json_null() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path("/api/comments/v2/comments"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("record.json");
    std::fs::write(
        &input,
        r#"{"recordId":"00000000-0000-0000-0000-000000000001","recordModel":"RISK_UNIT"}"#,
    )
    .unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "comment",
            "read-record",
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("empty comment succeeds");
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert!(output.is_null());
    let requests = server.received_requests().await.unwrap();
    let request = requests
        .iter()
        .find(|r| r.url.path() == "/api/comments/v2/comments")
        .unwrap();
    assert!(
        request
            .url
            .query_pairs()
            .any(|(k, v)| k == "recordModel" && v == "RISK_UNIT")
    );
}

#[tokio::test]
async fn document_link_sends_record_batch_to_v2_route() {
    let server = mock_server().await;
    let id = Uuid::from_u128(201);
    let record = Uuid::from_u128(202);
    let route = format!("/api/documents/v2/documents/{id}/link-records");
    Mock::given(method("POST")).and(path(route.clone())).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":id,"isReadonly":false,"fileName":"evidence.pdf","mimetype":"application/pdf","contentLength":10}))).mount(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("records.json");
    std::fs::write(
        &input,
        serde_json::to_vec(&serde_json::json!({"recordIds":[record],"recordModel":"RISK_UNIT"}))
            .unwrap(),
    )
    .unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "document",
            "link",
            &id.to_string(),
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("document link succeeds");
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(sent["recordIds"][0], record.to_string());
    assert_eq!(sent["recordModel"], "RISK_UNIT");
}

#[tokio::test]
async fn inventory_status_update_uses_v2_and_preserves_selection() {
    let server = mock_server().await;
    let id = Uuid::from_u128(301);
    let selection = Uuid::from_u128(302);
    let route = "/api/measurements/v2/inventory-lines/update-status";
    Mock::given(method("POST"))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({"selectionId":selection,"count":1,"status":"ACTIVE"}),
        ))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("status.json");
    std::fs::write(
        &input,
        serde_json::to_vec(&serde_json::json!({"source":"ids","status":"ACTIVE","ids":[id]}))
            .unwrap(),
    )
    .unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "inventory-line",
            "set-status",
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("status update succeeds");
    let requests = server.received_requests().await.unwrap();
    let req = requests.iter().find(|r| r.url.path() == route).unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
    assert_eq!(sent["ids"][0], id.to_string());
    assert_eq!(sent["source"], "ids");
}

#[tokio::test]
async fn formula_list_returns_typed_json() {
    let server = mock_server().await;
    let id = Uuid::from_u128(303);
    Mock::given(method("GET")).and(path("/api/measurements/v1/formulas")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{"id":id,"description":null,"expression":"x","formulaType":"SINGLE"}]))).mount(&server).await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "formula",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("formula list succeeds");
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output[0]["formulaType"], "SINGLE");
}

#[tokio::test]
async fn inventory_create_serializes_typed_fields_and_returns_measurement() {
    let server = mock_server().await;
    let id = Uuid::from_u128(310);
    let period = Uuid::from_u128(311);
    let org = Uuid::from_u128(312);
    Mock::given(method("POST")).and(path("/api/measurements/v1/inventory-lines")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"measurement":{"id":id,"reportingPeriodId":period,"organizationalUnitId":org,"dateGranularity":"YEAR","showAsRange":false,"startDate":"2025-01-01","endDate":"2025-12-31","isPreferredSource":true,"createdAt":"2026-01-01T00:00:00Z"},"customFields":[],"formulaTermValues":[]}))).mount(&server).await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("create.json");
    std::fs::write(&input,serde_json::to_vec(&serde_json::json!({"reportingPeriodId":period,"organizationalUnitId":org,"dateGranularity":"YEAR","showAsRange":false,"startDate":"2025-01-01","endDate":"2025-12-31"})).unwrap()).unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "inventory-line",
            "create",
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .expect("inventory create succeeds");
    let requests = server.received_requests().await.unwrap();
    let req = requests
        .iter()
        .find(|r| r.url.path() == "/api/measurements/v1/inventory-lines")
        .unwrap();
    let sent: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
    assert_eq!(sent["reportingPeriodId"], period.to_string());
    assert_eq!(sent["dateGranularity"], "YEAR");
    assert!(sent.get("id").is_none());
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["measurement"]["id"], id.to_string());
}

#[tokio::test]
async fn emission_keyword_and_attribute_queries_use_category_and_filters() {
    let server = mock_server().await;
    let category = "7428a57b-ec02-4cf4-90fe-b8d4df7a234e";
    let version = "f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2";
    Mock::given(method("GET"))
        .and(path("/api/emission-factors/v2/keywords"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{"activityTraitType":"TRANSPORT_NO_OPS","datasetVersionId":version,"keyword":"Flights - long-haul"}])))
        .mount(&server).await;
    Mock::given(method("GET"))
        .and(path("/api/emission-factors/v2/attributes"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!([{"value":"Economy class","group":null}])),
        )
        .mount(&server)
        .await;
    let server_uri = server.uri();
    for (command, extra) in [
        ("emission-keyword", vec![]),
        (
            "emission-attribute",
            vec![
                "--keyword",
                "Flights - long-haul",
                "--dataset-version-id",
                version,
            ],
        ),
    ] {
        let mut args = vec![
            "cad-cli",
            "--server-url",
            &server_uri,
            "--allow-insecure-http",
            "--output",
            "json",
            command,
            "list",
            "--activity-category-id",
            category,
        ];
        args.extend(extra);
        let terminal = FakeTerminal::default();
        run_cli(&args, &credentials(), &terminal).await.unwrap();
        let result: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
        assert_eq!(
            result[0][if command == "emission-keyword" {
                "keyword"
            } else {
                "value"
            }],
            if command == "emission-keyword" {
                "Flights - long-haul"
            } else {
                "Economy class"
            }
        );
    }
    let requests = server.received_requests().await.unwrap();
    let request = requests
        .iter()
        .find(|r| r.url.path().ends_with("/attributes"))
        .unwrap();
    let query: std::collections::HashMap<_, _> = request.url.query_pairs().collect();
    assert_eq!(query.get("activityCategoryId_equals").unwrap(), category);
    assert_eq!(query.get("keyword_equals").unwrap(), "Flights - long-haul");
    assert_eq!(query.get("datasetVersionId_equals").unwrap(), version);
}

#[tokio::test]
async fn matching_request_create_and_start_use_typed_contract() {
    let server = mock_server().await;
    let id = "00000000-0000-0000-0000-000000000001";
    let document = "00000000-0000-0000-0000-000000000002";
    let response = serde_json::json!({"id":id,"createdOn":"2026-01-01T00:00:00Z","userId":id,"status":"DRAFT","linesCount":null,"stage":"FILE_UPLOADED","fileMetadata":null,"documentId":document,"companyId":id,"sheetName":null,"sheetRange":null,"datasetIds":[]});
    Mock::given(method("POST"))
        .and(path("/api/bulk-matching/v1/matching-requests"))
        .respond_with(ResponseTemplate::new(201).set_body_json(&response))
        .mount(&server)
        .await;
    let start = format!("/api/bulk-matching/v1/matching-requests/{id}/start");
    Mock::given(method("POST"))
        .and(path(&start))
        .respond_with(ResponseTemplate::new(202).set_body_json(&response))
        .mount(&server)
        .await;
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("request.json");
    std::fs::write(&input, format!(r#"{{"documentId":"{document}"}}"#)).unwrap();
    let input = input.to_str().unwrap();
    let uri = server.uri();
    for args in [
        vec!["matching-request", "create", "--input", input],
        vec!["matching-request", "start", id],
    ] {
        let mut argv = vec![
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
        ];
        argv.extend(args);
        let terminal = FakeTerminal::default();
        run_cli(&argv, &credentials(), &terminal).await.unwrap();
        let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
        assert_eq!(output["id"], id);
    }
    let requests = server.received_requests().await.unwrap();
    let created = requests
        .iter()
        .find(|r| r.url.path() == "/api/bulk-matching/v1/matching-requests")
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&created.body).unwrap(),
        serde_json::json!({"documentId":document})
    );
    let started = requests.iter().find(|r| r.url.path() == start).unwrap();
    assert_eq!(started.body, [] as [u8; 0]);
}

#[tokio::test]
async fn matching_export_writes_bytes_without_overwriting_existing_file() {
    let server = mock_server().await;
    let id = "00000000-0000-0000-0000-000000000001";
    let route = format!("/api/bulk-matching/v1/matching-requests/{id}/export");
    Mock::given(method("GET"))
        .and(path(&route))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"xlsx-data".to_vec()))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("output.xlsx");
    let uri = server.uri();
    let args = [
        "cad-cli",
        "--server-url",
        &uri,
        "--allow-insecure-http",
        "--output",
        "json",
        "matching-request",
        "export",
        id,
        "--out",
        file.to_str().unwrap(),
    ];
    let terminal = FakeTerminal::default();
    run_cli(&args, &credentials(), &terminal).await.unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"xlsx-data");
    std::fs::write(&file, b"keep").unwrap();
    assert!(
        run_cli(&args, &credentials(), &FakeTerminal::default())
            .await
            .is_err()
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
}

#[tokio::test]
async fn matching_result_status_uses_request_body_and_reports_count() {
    let server = mock_server().await;
    let route = "/api/bulk-matching/v1/matching-results/status";
    Mock::given(method("PUT"))
        .and(path(route))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"updatedCount":1})),
        )
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("status.json");
    std::fs::write(
        &input,
        r#"{"resultIds":["00000000-0000-0000-0000-000000000001"],"status":"ACTIVE"}"#,
    )
    .unwrap();
    let uri = server.uri();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "matching-result",
            "set-status",
            "--input",
            input.to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["updatedCount"], 1);
    let requests = server.received_requests().await.unwrap();
    let request = requests.iter().find(|r| r.url.path() == route).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&request.body).unwrap()["status"],
        "ACTIVE"
    );
}

#[tokio::test]
async fn matching_document_preview_passes_sheet_and_range() {
    let server = mock_server().await;
    let id = "00000000-0000-0000-0000-000000000001";
    let route = format!("/api/bulk-matching/v1/documents/{id}/preview");
    let body = serde_json::json!({"documentId":id,"sheets":[],"sheetName":"Flights","range":"A1:B2","headers":["Flight"],"previewRowsHead":[{"Flight":"BRU"}],"previewRowsTail":[],"total":1,"dataTypes":{"Flight":"string"}});
    Mock::given(method("GET"))
        .and(path(&route))
        .respond_with(ResponseTemplate::new(200).set_body_json(&body))
        .mount(&server)
        .await;
    let uri = server.uri();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "matching-document",
            "preview",
            id,
            "--sheet-name",
            "Flights",
            "--range",
            "A1:B2",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["previewRowsHead"][0]["Flight"], "BRU");
    let requests = server.received_requests().await.unwrap();
    let req = requests.iter().find(|r| r.url.path() == route).unwrap();
    let query: std::collections::HashMap<_, _> = req.url.query_pairs().collect();
    assert_eq!(query.get("sheetName").unwrap(), "Flights");
    assert_eq!(query.get("range").unwrap(), "A1:B2");
}

#[tokio::test]
async fn emission_factor_get_uses_v2_route_and_returns_factor() {
    let server = mock_server().await;
    let id = "00000000-0000-0000-0000-000000000001";
    let route = format!("/api/emission-factors/v2/emission-factors/{id}");
    Mock::given(method("GET")).and(path(&route)).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":id,"keyword":"Flights - long-haul","attribute":"Economy class","unitId":null,"stageDetail":null,"reportingSplit":"DEFAULT","fingerprint":null,"activityTraitType":"TRANSPORT_NO_OPS","unitType":null}))).mount(&server).await;
    let uri = server.uri();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "emission-factor",
            "get",
            id,
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["attribute"], "Economy class");
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .any(|r| r.url.path() == route)
    );
}

#[tokio::test]
async fn emission_factor_list_similarity_uses_v1_and_returns_scores() {
    let server = mock_server().await;
    let version = "0083c8b5-eb47-4565-993d-cf596d1ab961";
    let id = "45fdccaf-18fd-4d85-a3ad-96ac9a0efd19";
    let path_name = "/api/emission-factors/v1/emission-factors";
    Mock::given(method("GET")).and(path(path_name)).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"count":1,"datasetType":"ECOINVENT","emissionFactors":[{"id":id,"keyword":"banana production","attribute":"Costa Rica","unitId":null,"similarity":0.45}]}))).mount(&server).await;
    let uri = server.uri();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "emission-factor",
            "list",
            "--dataset-version-id",
            version,
            "--similarity",
            "banana",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let result: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(result["emissionFactors"][0]["similarity"], 0.45);
    let requests = server.received_requests().await.unwrap();
    let req = requests.iter().find(|r| r.url.path() == path_name).unwrap();
    let query: std::collections::HashMap<_, _> = req.url.query_pairs().collect();
    assert_eq!(query.get("embedding_vectorSimilarity").unwrap(), "banana");
    assert_eq!(query.get("order").unwrap(), "similarity_desc");
    assert_eq!(query.get("datasetVersionId_equals").unwrap(), version);
}

#[tokio::test]
async fn emission_factor_connected_similarity_uses_v2_search() {
    let server = mock_server().await;
    let route = "/api/emission-factors/v2/emission-factors";
    Mock::given(method("GET"))
        .and(path(route))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"count":0,"emissionFactors":[]})),
        )
        .mount(&server)
        .await;
    let uri = server.uri();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &uri,
            "--allow-insecure-http",
            "--output",
            "json",
            "emission-factor",
            "list-connected",
            "--similarity",
            "banana",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let requests = server.received_requests().await.unwrap();
    let req = requests.iter().find(|r| r.url.path() == route).unwrap();
    let query: std::collections::HashMap<_, _> = req.url.query_pairs().collect();
    assert_eq!(query.get("embedding_vectorSimilarity").unwrap(), "banana");
    assert_eq!(query.get("order").unwrap(), "similarity_desc");
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output["count"], 0);
}

#[tokio::test]
async fn user_create_posts_selected_company_and_returns_created_user() {
    let server = mock_server().await;
    let input_json = serde_json::json!({
        "firstName": "Ada", "lastName": "Lovelace", "email": "ada@example.com",
        "isAdmin": false, "isReadonly": false, "isReadonlyLimited": false, "language": "FR"
    });
    let mut expected = input_json.clone();
    expected["companyId"] = serde_json::json!(COMPANY_ID);
    let mut response = expected.clone();
    response["id"] = serde_json::json!(Uuid::nil());
    response["isConsultant"] = serde_json::json!(false);
    response["status"] = serde_json::json!("INVITED");
    response["loginSecurity"] = serde_json::json!("PASSWORD");
    Mock::given(method("POST"))
        .and(path("/api/accounts/v1/users"))
        .and(body_json(expected))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;
    let mut input = tempfile::NamedTempFile::new().unwrap();
    write!(input, "{input_json}").unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "user",
            "create",
            "--input",
            input.path().to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let actual: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(actual["companyId"], serde_json::json!(COMPANY_ID));
    assert_eq!(actual["email"], "ada@example.com");
    assert_eq!(
        request_paths(&server).await,
        [
            format!("GET {IDENTITY_PATH}"),
            "POST /api/accounts/v1/users".into()
        ]
    );
}

#[tokio::test]
async fn company_update_posts_matching_path_and_body_ids() {
    let server = mock_server().await;
    let endpoint = format!("{COMPANIES_PATH}/{COMPANY_ID}");
    Mock::given(method("PUT")).and(path(endpoint.as_str()))
        .and(body_json(serde_json::json!({"id": COMPANY_ID, "name": "Acme", "displayName": "Acme NV"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":COMPANY_ID,"name":"Acme","displayName":"Acme NV","createdAt":"2026-01-01T00:00:00Z","isConsultingCompany":false,"isDemoCompany":false,"availableClientCompanies":null,"companyStatus":"ACTIVE"})))
        .expect(1).mount(&server).await;
    let mut input = tempfile::NamedTempFile::new().unwrap();
    write!(input, "{{\"name\":\"Acme\",\"displayName\":\"Acme NV\"}}").unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "company",
            "update",
            &COMPANY_ID.to_string(),
            "--input",
            input.path().to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(value["displayName"], "Acme NV");
}

#[tokio::test]
async fn user_update_posts_matching_path_and_body_ids() {
    let server = mock_server().await;
    let user_id = Uuid::from_u128(43);
    let endpoint = format!("/api/accounts/v1/users/{user_id}");
    let input_json = serde_json::json!({"firstName":"Ada", "lastName":"Lovelace", "email":null, "isAdmin":false, "isReadonly":true, "isReadonlyLimited":false, "language":"FR"});
    let mut expected = input_json.clone();
    expected["id"] = serde_json::json!(user_id);
    let mut response = expected.clone();
    response["companyId"] = serde_json::json!(COMPANY_ID);
    response["isConsultant"] = serde_json::json!(false);
    response["status"] = serde_json::json!("ACTIVE");
    Mock::given(method("PUT"))
        .and(path(endpoint.as_str()))
        .and(body_json(expected))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;
    let mut input = tempfile::NamedTempFile::new().unwrap();
    write!(input, "{input_json}").unwrap();
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "user",
            "update",
            &user_id.to_string(),
            "--input",
            input.path().to_str().unwrap(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(value["id"], serde_json::json!(user_id));
    assert_eq!(value["isReadonly"], true);
}

#[tokio::test]
async fn publisher_list_returns_json_records() {
    let server = mock_server().await;
    Mock::given(method("GET"))
        .and(path("/api/emission-factors/v1/publishers"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id":Uuid::nil(),"name":"Agency","shortName":"AG","longName":"Agency name"
            }])),
        )
        .expect(1)
        .mount(&server)
        .await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "publisher",
            "list",
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output[0]["shortName"], "AG");
}

#[tokio::test]
async fn publication_list_passes_dataset_version_filter() {
    let server = mock_server().await;
    let version = Uuid::from_u128(42);
    Mock::given(method("GET")).and(path("/api/emission-factors/v1/publications"))
        .and(wiremock::matchers::query_param("datasetVersionId_equals", version.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([{
            "id":Uuid::nil(),"name":"Study","url":null,"publishedOn":"2024-01-31","publisherId":Uuid::nil()
        }]))).expect(1).mount(&server).await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "publication",
            "list",
            "--dataset-version-id",
            &version.to_string(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let output: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(output[0]["publishedOn"], "2024-01-31");
}

#[tokio::test]
async fn request_item_get_returns_request_json() {
    let server = mock_server().await;
    let id = Uuid::nil();
    Mock::given(method("GET")).and(path(format!("/api/requests/v1/request-items/{id}")))
      .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"id":id,"organizationalUnitId":COMPANY_ID,"reportingPeriodId":COMPANY_ID,"itemNumber":1,"description":"Electricity","emailBody":"Please supply data","requestItemStatus":"DRAFT","requestDeadline":"2027-12-31","templateType":"NO_TEMPLATE","templateDocumentId":null,"sourceRequestItemId":null,"emails":["user@example.com"],"activityCategoryId":null,"datasetVersionId":null,"dataLandingPageToken":null,"isDefaultEmailBody":false,"dataDocumentId":null}))).expect(1).mount(&server).await;
    let terminal = FakeTerminal::default();
    run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "--output",
            "json",
            "request-item",
            "get",
            &id.to_string(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&terminal.stdout()).unwrap();
    assert_eq!(value["description"], "Electricity");
}

#[tokio::test]
async fn request_item_send_emails_requires_confirmation() {
    let server = mock_server().await;
    let terminal = FakeTerminal::default();
    let error = run_cli(
        &[
            "cad-cli",
            "--server-url",
            &server.uri(),
            "--allow-insecure-http",
            "request-item",
            "send-emails",
            &Uuid::nil().to_string(),
        ],
        &credentials(),
        &terminal,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("require confirmation"));
    assert_eq!(
        request_paths(&server).await,
        [format!("GET {IDENTITY_PATH}")]
    );
}
