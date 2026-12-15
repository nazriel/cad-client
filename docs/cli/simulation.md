# cad-cli simulation

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage simulations and inspect their results.

```console
cad-cli simulation [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-simulation-list) | List simulations |
| [`get`](#cad-cli-simulation-get) | Get a simulation by ID |
| [`update`](#cad-cli-simulation-update) | Update a simulation from ID-free JSON |
| [`delete`](#cad-cli-simulation-delete) | Delete a simulation after confirmation |
| [`status`](#cad-cli-simulation-status) | Inspect calculation status |
| [`results`](#cad-cli-simulation-results) | Read a page of simulation results |
| [`calculate`](#cad-cli-simulation-calculate) | Start a simulation calculation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli simulation list

List simulations.

```console
cad-cli simulation list [OPTIONS]
```

### Examples

List simulations:

```console
cad-cli --output json simulation list
```

## cad-cli simulation get

Get a simulation by ID.

```console
cad-cli simulation get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get a simulation:

```console
cad-cli --output json simulation get 00000000-0000-0000-0000-000000000001
```

## cad-cli simulation update

Update a simulation from ID-free JSON.

```console
cad-cli simulation update [OPTIONS] --input <INPUT> <ID>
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

Update a simulation:

```console
cad-cli --output json simulation update 00000000-0000-0000-0000-000000000001 --input simulation.json
```

## cad-cli simulation delete

Delete a simulation after confirmation.

```console
cad-cli simulation delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete a simulation without prompting:

```console
cad-cli simulation delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli simulation status

Inspect calculation status.

```console
cad-cli simulation status [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Inspect a calculation:

```console
cad-cli --output json simulation status 00000000-0000-0000-0000-000000000001
```

## cad-cli simulation results

Read a page of simulation results.

```console
cad-cli simulation results [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Simulation ID. |

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page number. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 1000. Default: `1000`. |

### Examples

Read a page of results:

```console
cad-cli --output json simulation results 00000000-0000-0000-0000-000000000001 --page 1 --limit 100
```

## cad-cli simulation calculate

Start a simulation calculation.

```console
cad-cli simulation calculate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Start a calculation:

```console
cad-cli --output json simulation calculate 00000000-0000-0000-0000-000000000001
```
