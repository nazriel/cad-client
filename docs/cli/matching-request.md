# cad-cli matching-request

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage bulk-matching requests.

```console
cad-cli matching-request [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-matching-request-list) | List matching requests |
| [`create`](#cad-cli-matching-request-create) | Create a matching request from JSON input |
| [`get`](#cad-cli-matching-request-get) | Get a matching request by ID |
| [`patch`](#cad-cli-matching-request-patch) | Patch a matching request using JSON input |
| [`tracking`](#cad-cli-matching-request-tracking) | Get matching progress |
| [`inspect`](#cad-cli-matching-request-inspect) | Inspect the source file for a request |
| [`start`](#cad-cli-matching-request-start) | Start matching a request |
| [`export`](#cad-cli-matching-request-export) | Download the matching result spreadsheet to a file |

Every command also accepts the [global options](README.md#global-options).

## cad-cli matching-request list

List matching requests.

```console
cad-cli matching-request list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |
| `--order <ORDER>` |  |

### Examples

List matching requests:

```console
cad-cli --output json matching-request list
```

## cad-cli matching-request create

Create a matching request from JSON input.

```console
cad-cli matching-request create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a matching request:

```console
cad-cli --output json matching-request create --input request.json
```

## cad-cli matching-request get

Get a matching request by ID.

```console
cad-cli matching-request get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read a matching request:

```console
cad-cli --output json matching-request get 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-request patch

Patch a matching request using JSON input.

```console
cad-cli matching-request patch [OPTIONS] --input <INPUT> <ID>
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

Update a matching request:

```console
cad-cli --output json matching-request patch 00000000-0000-0000-0000-000000000001 --input changes.json
```

## cad-cli matching-request tracking

Get matching progress.

```console
cad-cli matching-request tracking [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read matching progress:

```console
cad-cli --output json matching-request tracking 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-request inspect

Inspect the source file for a request.

```console
cad-cli matching-request inspect [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Inspect a matching request:

```console
cad-cli --output json matching-request inspect 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-request start

Start matching a request.

```console
cad-cli matching-request start [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Start matching:

```console
cad-cli --output json matching-request start 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-request export

Download the matching result spreadsheet to a file.

```console
cad-cli matching-request export [OPTIONS] --out <OUT> <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` |  |

### Options

| Option | Description |
|---|---|
| `--out <OUT>` | Required. |
| `--force` |  |

### Examples

Download a matching export:

```console
cad-cli --output json matching-request export 00000000-0000-0000-0000-000000000001 --out results.xlsx
```
