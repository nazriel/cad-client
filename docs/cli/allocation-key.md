# cad-cli allocation-key

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage allocation-key.

```console
cad-cli allocation-key [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-allocation-key-list) | List a page |
| [`stats`](#cad-cli-allocation-key-stats) | List a page of statistics |
| [`create`](#cad-cli-allocation-key-create) | Create from JSON input |
| [`update`](#cad-cli-allocation-key-update) | Replace from JSON input |
| [`duplicate`](#cad-cli-allocation-key-duplicate) | Duplicate a resource |
| [`set-status`](#cad-cli-allocation-key-set-status) | Set lifecycle status from JSON input; deletion requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli allocation-key list

List a page.

```console
cad-cli allocation-key list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List resources:

```console
cad-cli --output json allocation-key list
```

## cad-cli allocation-key stats

List a page of statistics.

```console
cad-cli allocation-key stats [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List statistics:

```console
cad-cli --output json allocation-key stats
```

## cad-cli allocation-key create

Create from JSON input.

```console
cad-cli allocation-key create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource:

```console
cad-cli --output json allocation-key create --input item.json
```

## cad-cli allocation-key update

Replace from JSON input.

```console
cad-cli allocation-key update [OPTIONS] --input <INPUT> <ID>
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

Replace a resource:

```console
cad-cli --output json allocation-key update 00000000-0000-0000-0000-000000000001 --input item.json
```

## cad-cli allocation-key duplicate

Duplicate a resource.

```console
cad-cli allocation-key duplicate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Duplicate a resource:

```console
cad-cli --output json allocation-key duplicate 00000000-0000-0000-0000-000000000001
```

## cad-cli allocation-key set-status

Set lifecycle status from JSON input; deletion requires confirmation.

```console
cad-cli allocation-key set-status [OPTIONS] --input <INPUT> <ID>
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

Set the status:

```console
cad-cli --output json allocation-key set-status 00000000-0000-0000-0000-000000000001 --input status.json
```
