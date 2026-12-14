# cad-cli simulation-group

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage simulation groups.

```console
cad-cli simulation-group [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-simulation-group-list) | List simulation groups with optional server-side filters |
| [`get`](#cad-cli-simulation-group-get) | Get one resource |
| [`create`](#cad-cli-simulation-group-create) | Create from JSON --input <file\|-> |
| [`update`](#cad-cli-simulation-group-update) | Replace from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-simulation-group-delete) | Delete after confirmation |
| [`set-status`](#cad-cli-simulation-group-set-status) | Change resource status; deleted requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli simulation-group list

List simulation groups with optional server-side filters.

```console
cad-cli simulation-group list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--simulation-id <SIMULATION_ID>` | Filter by simulation ID. |

### Examples

List simulation groups:

```console
cad-cli --output json simulation-group list
```

## cad-cli simulation-group get

Get one resource.

```console
cad-cli simulation-group get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json simulation-group get 00000000-0000-0000-0000-000000000001
```

## cad-cli simulation-group create

Create from JSON --input <file|->.

```console
cad-cli simulation-group create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource from JSON:

```console
cad-cli --output json simulation-group create --input input.json
```

## cad-cli simulation-group update

Replace from ID-free JSON --input <file|->.

```console
cad-cli simulation-group update [OPTIONS] --input <INPUT> <ID>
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
cad-cli --output json simulation-group update 00000000-0000-0000-0000-000000000001 --input input.json
```

## cad-cli simulation-group delete

Delete after confirmation.

```console
cad-cli simulation-group delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete without prompting:

```console
cad-cli simulation-group delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli simulation-group set-status

Change resource status; deleted requires confirmation.

```console
cad-cli simulation-group set-status [OPTIONS] <ID> <STATUS>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Resource ID. |
| `<STATUS>` | New status. Values: `draft`, `active`, `deleted`. |

### Examples

Change resource status:

```console
cad-cli --output json simulation-group set-status 00000000-0000-0000-0000-000000000001 active
```
