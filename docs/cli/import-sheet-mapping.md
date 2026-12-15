# cad-cli import-sheet-mapping

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage import sheet mappings.

```console
cad-cli import-sheet-mapping [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-import-sheet-mapping-list) | List sheet mappings of an import |
| [`activate`](#cad-cli-import-sheet-mapping-activate) | Activate a sheet mapping |
| [`update`](#cad-cli-import-sheet-mapping-update) | Update a sheet range from JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import-sheet-mapping list

List sheet mappings of an import.

```console
cad-cli import-sheet-mapping list [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List an import's sheets:

```console
cad-cli --output json import-sheet-mapping list 00000000-0000-0000-0000-000000000001
```

## cad-cli import-sheet-mapping activate

Activate a sheet mapping.

```console
cad-cli import-sheet-mapping activate [OPTIONS] <IMPORT_ID> <SHEET_ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<IMPORT_ID>` | Parent import ID. |
| `<SHEET_ID>` | Sheet mapping ID. |

### Examples

Activate a sheet:

```console
cad-cli --output json import-sheet-mapping activate 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002
```

## cad-cli import-sheet-mapping update

Update a sheet range from JSON --input <file|->.

```console
cad-cli import-sheet-mapping update [OPTIONS] --input <INPUT> <IMPORT_ID> <SHEET_ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<IMPORT_ID>` | Parent import ID. |
| `<SHEET_ID>` | Sheet mapping ID. |

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Update a sheet range:

```console
cad-cli --output json import-sheet-mapping update 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002 --input range.json
```
