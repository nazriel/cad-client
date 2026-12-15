# cad-cli import-value-mapping

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage import value mappings.

```console
cad-cli import-value-mapping [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-import-value-mapping-list) | List an import's value mappings |
| [`update`](#cad-cli-import-value-mapping-update) | Update mappings from a JSON array --input <file\|-> |
| [`initialize`](#cad-cli-import-value-mapping-initialize) | Initialize mappings |
| [`suggest`](#cad-cli-import-value-mapping-suggest) | Request an AI suggestion for a mapping |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import-value-mapping list

List an import's value mappings.

```console
cad-cli import-value-mapping list [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List value mappings:

```console
cad-cli --output json import-value-mapping list 00000000-0000-0000-0000-000000000001
```

## cad-cli import-value-mapping update

Update mappings from a JSON array --input <file|->.

```console
cad-cli import-value-mapping update [OPTIONS] --input <INPUT> <ID>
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

Update value mappings:

```console
cad-cli --output json import-value-mapping update 00000000-0000-0000-0000-000000000001 --input values.json
```

## cad-cli import-value-mapping initialize

Initialize mappings.

```console
cad-cli import-value-mapping initialize [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Initialize value mappings:

```console
cad-cli --output json import-value-mapping initialize 00000000-0000-0000-0000-000000000001
```

## cad-cli import-value-mapping suggest

Request an AI suggestion for a mapping.

```console
cad-cli import-value-mapping suggest [OPTIONS] <IMPORT_ID> <MAPPING_ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<IMPORT_ID>` | Parent import ID. |
| `<MAPPING_ID>` | Value-mapping ID. |

### Examples

Request an AI suggestion:

```console
cad-cli --output json import-value-mapping suggest 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002
```
