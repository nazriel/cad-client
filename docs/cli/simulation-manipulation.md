# cad-cli simulation-manipulation

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage simulation manipulations.

```console
cad-cli simulation-manipulation [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-simulation-manipulation-list) | List simulation manipulations with optional server-side filters |
| [`get`](#cad-cli-simulation-manipulation-get) | Get one resource |
| [`create`](#cad-cli-simulation-manipulation-create) | Create from JSON --input <file\|-> |
| [`update`](#cad-cli-simulation-manipulation-update) | Replace from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-simulation-manipulation-delete) | Delete after confirmation |
| [`set-status`](#cad-cli-simulation-manipulation-set-status) | Change resource status; deleted requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli simulation-manipulation list

List simulation manipulations with optional server-side filters.

```console
cad-cli simulation-manipulation list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--simulation-id <SIMULATION>` | Filter by simulation ID. |
| `--group-id <GROUP>` | Filter by group ID. |
| `--action-id <ACTION>` | Filter by action ID. |

### Examples

List simulation manipulations:

```console
cad-cli --output json simulation-manipulation list
```

## cad-cli simulation-manipulation get

Get one resource.

```console
cad-cli simulation-manipulation get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json simulation-manipulation get 00000000-0000-0000-0000-000000000001
```

## cad-cli simulation-manipulation create

Create from JSON --input <file|->.

```console
cad-cli simulation-manipulation create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource from JSON:

```console
cad-cli --output json simulation-manipulation create --input input.json
```

## cad-cli simulation-manipulation update

Replace from ID-free JSON --input <file|->.

```console
cad-cli simulation-manipulation update [OPTIONS] --input <INPUT> <ID>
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
cad-cli --output json simulation-manipulation update 00000000-0000-0000-0000-000000000001 --input input.json
```

## cad-cli simulation-manipulation delete

Delete after confirmation.

```console
cad-cli simulation-manipulation delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete without prompting:

```console
cad-cli simulation-manipulation delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli simulation-manipulation set-status

Change resource status; deleted requires confirmation.

```console
cad-cli simulation-manipulation set-status [OPTIONS] <ID> <STATUS>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Resource ID. |
| `<STATUS>` | New status. Values: `draft`, `active`, `deleted`. |

### Examples

Change resource status:

```console
cad-cli --output json simulation-manipulation set-status 00000000-0000-0000-0000-000000000001 active
```
