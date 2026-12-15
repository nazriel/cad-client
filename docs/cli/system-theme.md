# cad-cli system-theme

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage system-theme.

```console
cad-cli system-theme [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-system-theme-list) | List system themes |
| [`update`](#cad-cli-system-theme-update) | Replace a system theme from JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli system-theme list

List system themes.

```console
cad-cli system-theme list [OPTIONS]
```

### Examples

List system themes:

```console
cad-cli --output json system-theme list
```

## cad-cli system-theme update

Replace a system theme from JSON --input <file|->.

```console
cad-cli system-theme update [OPTIONS] --input <INPUT> <ID>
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

Replace a system theme:

```console
cad-cli --output json system-theme update 00000000-0000-0000-0000-000000000001 --input theme.json
```
