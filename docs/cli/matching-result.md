# cad-cli matching-result

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage bulk-matching results.

```console
cad-cli matching-result [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-matching-result-list) | List results for a matching request |
| [`get`](#cad-cli-matching-result-get) | Get a result by ID |
| [`patch`](#cad-cli-matching-result-patch) | Patch selected results from JSON input |
| [`set-status`](#cad-cli-matching-result-set-status) | Set selected result status from JSON input; deletion requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli matching-result list

List results for a matching request.

```console
cad-cli matching-result list [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` |  |

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |
| `--order <ORDER>` |  |

### Examples

List results for a request:

```console
cad-cli --output json matching-result list 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-result get

Get a result by ID.

```console
cad-cli matching-result get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read a result:

```console
cad-cli --output json matching-result get 00000000-0000-0000-0000-000000000001
```

## cad-cli matching-result patch

Patch selected results from JSON input.

```console
cad-cli matching-result patch [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Update results:

```console
cad-cli --output json matching-result patch --input changes.json
```

## cad-cli matching-result set-status

Set selected result status from JSON input; deletion requires confirmation.

```console
cad-cli matching-result set-status [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Set result status:

```console
cad-cli --output json matching-result set-status --input status.json --yes
```
