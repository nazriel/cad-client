# cad-cli simulation-action

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage simulation actions and templates.

```console
cad-cli simulation-action [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-simulation-action-list) | List simulation actions with optional server-side filters |
| [`get`](#cad-cli-simulation-action-get) | Get one resource |
| [`create`](#cad-cli-simulation-action-create) | Create from JSON --input <file\|-> |
| [`update`](#cad-cli-simulation-action-update) | Replace from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-simulation-action-delete) | Delete after confirmation |
| [`set-status`](#cad-cli-simulation-action-set-status) | Change resource status; deleted requires confirmation |
| [`templates`](#cad-cli-simulation-action-templates) | List action and manipulation templates |

Every command also accepts the [global options](README.md#global-options).

## cad-cli simulation-action list

List simulation actions with optional server-side filters.

```console
cad-cli simulation-action list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--simulation-id <SIMULATION_ID>` | Filter by simulation ID. |
| `--group-id <GROUP_ID>` | Filter by group ID. |

### Examples

List simulation actions:

```console
cad-cli --output json simulation-action list
```

## cad-cli simulation-action get

Get one resource.

```console
cad-cli simulation-action get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json simulation-action get 00000000-0000-0000-0000-000000000001
```

## cad-cli simulation-action create

Create from JSON --input <file|->.

```console
cad-cli simulation-action create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource from JSON:

```console
cad-cli --output json simulation-action create --input input.json
```

## cad-cli simulation-action update

Replace from ID-free JSON --input <file|->.

```console
cad-cli simulation-action update [OPTIONS] --input <INPUT> <ID>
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
cad-cli --output json simulation-action update 00000000-0000-0000-0000-000000000001 --input input.json
```

## cad-cli simulation-action delete

Delete after confirmation.

```console
cad-cli simulation-action delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete without prompting:

```console
cad-cli simulation-action delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli simulation-action set-status

Change resource status; deleted requires confirmation.

```console
cad-cli simulation-action set-status [OPTIONS] <ID> <STATUS>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Resource ID. |
| `<STATUS>` | New status. Values: `draft`, `active`, `deleted`. |

### Examples

Change resource status:

```console
cad-cli --output json simulation-action set-status 00000000-0000-0000-0000-000000000001 active
```

## cad-cli simulation-action templates

List action and manipulation templates.

```console
cad-cli simulation-action templates [OPTIONS]
```

### Examples

List action and manipulation templates:

```console
cad-cli --output json simulation-action templates
```
