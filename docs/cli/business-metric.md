# cad-cli business-metric

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage business metrics.

```console
cad-cli business-metric [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-business-metric-list) | List business metrics |
| [`get`](#cad-cli-business-metric-get) | Get one resource |
| [`create`](#cad-cli-business-metric-create) | Create from JSON --input <file\|-> |
| [`update`](#cad-cli-business-metric-update) | Update from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-business-metric-delete) | Delete after confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli business-metric list

List business metrics.

```console
cad-cli business-metric list [OPTIONS]
```

### Examples

List business metrics:

```console
cad-cli --output json business-metric list
```

## cad-cli business-metric get

Get one resource.

```console
cad-cli business-metric get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json business-metric get 00000000-0000-0000-0000-000000000001
```

## cad-cli business-metric create

Create from JSON --input <file|->.

```console
cad-cli business-metric create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource from JSON:

```console
cad-cli --output json business-metric create --input input.json
```

## cad-cli business-metric update

Update from ID-free JSON --input <file|->.

```console
cad-cli business-metric update [OPTIONS] --input <INPUT> <ID>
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
cad-cli --output json business-metric update 00000000-0000-0000-0000-000000000001 --input input.json
```

## cad-cli business-metric delete

Delete after confirmation.

```console
cad-cli business-metric delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete without prompting:

```console
cad-cli business-metric delete 00000000-0000-0000-0000-000000000001 --yes
```
