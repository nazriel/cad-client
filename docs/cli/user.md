# cad-cli user

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Create users in the selected company.

```console
cad-cli user [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`create`](#cad-cli-user-create) | Create a user in the selected company from JSON --input <file\|-> |
| [`update`](#cad-cli-user-update) | Replace a user's editable fields from JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli user create

Create a user in the selected company from JSON --input <file|->.

```console
cad-cli user create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a user in the selected company from JSON:

```console
cad-cli user create --input user.json
```

## cad-cli user update

Replace a user's editable fields from JSON --input <file|->.

```console
cad-cli user update [OPTIONS] --input <INPUT> <ID>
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

Replace a user's editable fields:

```console
cad-cli user update 00000000-0000-0000-0000-000000000001 --input user.json
```
