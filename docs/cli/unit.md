# cad-cli unit

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage measurement units.

```console
cad-cli unit [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-unit-list) | List units, optionally filtering by exact name |
| [`get`](#cad-cli-unit-get) | Get a unit by ID |
| [`create`](#cad-cli-unit-create) | Create a unit from JSON --input <file\|-> |
| [`update`](#cad-cli-unit-update) | Update a unit from ID-free JSON --input <file\|-> |
| [`delete`](#cad-cli-unit-delete) | Delete a unit after confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli unit list

List units, optionally filtering by exact name.

```console
cad-cli unit list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--name-equals <NAME_EQUALS>` | Filter by exact name on the server. |

### Examples

List units with an exact name:

```console
cad-cli --output json unit list --name-equals kg
```

## cad-cli unit get

Get a unit by ID.

```console
cad-cli unit get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get a unit by ID:

```console
cad-cli --output json unit get 00000000-0000-0000-0000-000000000001
```

## cad-cli unit create

Create a unit from JSON --input <file|->.

```console
cad-cli unit create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a unit from JSON:

```console
cad-cli --output json unit create --input unit.json
```

## cad-cli unit update

Update a unit from ID-free JSON --input <file|->.

```console
cad-cli unit update [OPTIONS] --input <INPUT> <ID>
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

Update a unit from JSON:

```console
cad-cli --output json unit update 00000000-0000-0000-0000-000000000001 --input unit.json
```

## cad-cli unit delete

Delete a unit after confirmation.

```console
cad-cli unit delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete a unit without prompting:

```console
cad-cli unit delete 00000000-0000-0000-0000-000000000001 --yes
```
