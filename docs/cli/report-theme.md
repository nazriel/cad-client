# cad-cli report-theme

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage report themes.

```console
cad-cli report-theme [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-report-theme-list) | List report themes |
| [`update`](#cad-cli-report-theme-update) | Update from ID-free JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli report-theme list

List report themes.

```console
cad-cli report-theme list [OPTIONS]
```

### Examples

List report themes:

```console
cad-cli --output json report-theme list
```

## cad-cli report-theme update

Update from ID-free JSON --input <file|->.

```console
cad-cli report-theme update [OPTIONS] --input <INPUT> <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Update from JSON:

```console
cad-cli --output json report-theme update 00000000-0000-0000-0000-000000000001 --input input.json
```
