# cad-cli target

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage individual company targets.

```console
cad-cli target [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-target-list) | List individual targets in the company's target set |
| [`update`](#cad-cli-target-update) | Update an individual target from ID-free JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli target list

List individual targets in the company's target set.

```console
cad-cli target list [OPTIONS]
```

### Examples

List the company's targets:

```console
cad-cli --output json target list
```

## cad-cli target update

Update an individual target from ID-free JSON --input <file|->.

```console
cad-cli target update [OPTIONS] --input <INPUT> <ID>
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

Update a target using its ID:

```console
cad-cli target update 00000000-0000-0000-0000-000000000001 --input target.json
```
