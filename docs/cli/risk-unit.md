# cad-cli risk-unit

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage risk-unit.

```console
cad-cli risk-unit [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-risk-unit-list) | List a page of risk units |
| [`stats`](#cad-cli-risk-unit-stats) | List a page of risk-unit statistics |
| [`create`](#cad-cli-risk-unit-create) | Create a risk unit from JSON --input <file\|-> |
| [`update`](#cad-cli-risk-unit-update) | Replace a risk unit from JSON --input <file\|-> |
| [`duplicate`](#cad-cli-risk-unit-duplicate) | Duplicate a risk unit |

Every command also accepts the [global options](README.md#global-options).

## cad-cli risk-unit list

List a page of risk units.

```console
cad-cli risk-unit list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List risk units:

```console
cad-cli --output json risk-unit list
```

## cad-cli risk-unit stats

List a page of risk-unit statistics.

```console
cad-cli risk-unit stats [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List risk-unit statistics:

```console
cad-cli --output json risk-unit stats
```

## cad-cli risk-unit create

Create a risk unit from JSON --input <file|->.

```console
cad-cli risk-unit create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a risk unit:

```console
cad-cli --output json risk-unit create --input risk.json
```

## cad-cli risk-unit update

Replace a risk unit from JSON --input <file|->.

```console
cad-cli risk-unit update [OPTIONS] --input <INPUT> <ID>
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

Replace a risk unit:

```console
cad-cli --output json risk-unit update 00000000-0000-0000-0000-000000000001 --input risk.json
```

## cad-cli risk-unit duplicate

Duplicate a risk unit.

```console
cad-cli risk-unit duplicate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Duplicate a risk unit:

```console
cad-cli --output json risk-unit duplicate 00000000-0000-0000-0000-000000000001
```
