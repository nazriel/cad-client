# cad-cli business-metric-value

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage business metric values.

```console
cad-cli business-metric-value [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-business-metric-value-list) | List business metric values |
| [`get`](#cad-cli-business-metric-value-get) | Get one resource |
| [`create`](#cad-cli-business-metric-value-create) | Create from JSON --input <file\|-> |
| [`update`](#cad-cli-business-metric-value-update) | Update from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-business-metric-value-delete) | Delete after confirmation |
| [`duplicate`](#cad-cli-business-metric-value-duplicate) | Duplicate a metric value |
| [`set-status`](#cad-cli-business-metric-value-set-status) | Change a metric value status; deleted requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli business-metric-value list

List business metric values.

```console
cad-cli business-metric-value list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform-native ordering expression. |

### Examples

List business metric values:

```console
cad-cli --output json business-metric-value list
```

## cad-cli business-metric-value get

Get one resource.

```console
cad-cli business-metric-value get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json business-metric-value get 00000000-0000-0000-0000-000000000001
```

## cad-cli business-metric-value create

Create from JSON --input <file|->.

```console
cad-cli business-metric-value create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource from JSON:

```console
cad-cli --output json business-metric-value create --input input.json
```

## cad-cli business-metric-value update

Update from ID-free JSON --input <file|->.

```console
cad-cli business-metric-value update [OPTIONS] --input <INPUT> <ID>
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

Update a resource from JSON:

```console
cad-cli --output json business-metric-value update 00000000-0000-0000-0000-000000000001 --input input.json
```

## cad-cli business-metric-value delete

Delete after confirmation.

```console
cad-cli business-metric-value delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete without prompting:

```console
cad-cli business-metric-value delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli business-metric-value duplicate

Duplicate a metric value.

```console
cad-cli business-metric-value duplicate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Duplicate a metric value:

```console
cad-cli --output json business-metric-value duplicate 00000000-0000-0000-0000-000000000001
```

## cad-cli business-metric-value set-status

Change a metric value status; deleted requires confirmation.

```console
cad-cli business-metric-value set-status [OPTIONS] <ID> <STATUS>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Metric value ID. |
| `<STATUS>` | New status. Values: `draft`, `active`, `deleted`. |

### Examples

Change metric value status:

```console
cad-cli --output json business-metric-value set-status 00000000-0000-0000-0000-000000000001 active
```
