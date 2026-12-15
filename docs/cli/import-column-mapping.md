# cad-cli import-column-mapping

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage import column mappings.

```console
cad-cli import-column-mapping [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-import-column-mapping-list) | List an import's column mappings |
| [`available`](#cad-cli-import-column-mapping-available) | List available destination columns |
| [`update`](#cad-cli-import-column-mapping-update) | Update mappings from JSON --input <file\|-> |
| [`initialize`](#cad-cli-import-column-mapping-initialize) | Initialize mappings |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import-column-mapping list

List an import's column mappings.

```console
cad-cli import-column-mapping list [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List column mappings:

```console
cad-cli --output json import-column-mapping list 00000000-0000-0000-0000-000000000001
```

## cad-cli import-column-mapping available

List available destination columns.

```console
cad-cli import-column-mapping available [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List available destination columns:

```console
cad-cli --output json import-column-mapping available 00000000-0000-0000-0000-000000000001
```

## cad-cli import-column-mapping update

Update mappings from JSON --input <file|->.

```console
cad-cli import-column-mapping update [OPTIONS] --input <INPUT> <ID>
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

Update column mappings:

```console
cad-cli --output json import-column-mapping update 00000000-0000-0000-0000-000000000001 --input columns.json
```

## cad-cli import-column-mapping initialize

Initialize mappings.

```console
cad-cli import-column-mapping initialize [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Initialize column mappings:

```console
cad-cli --output json import-column-mapping initialize 00000000-0000-0000-0000-000000000001
```
