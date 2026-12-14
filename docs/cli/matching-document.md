# cad-cli matching-document

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Preview bulk-matching documents.

```console
cad-cli matching-document [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`preview`](#cad-cli-matching-document-preview) | Preview an uploaded spreadsheet, optionally selecting a sheet and range |

Every command also accepts the [global options](README.md#global-options).

## cad-cli matching-document preview

Preview an uploaded spreadsheet, optionally selecting a sheet and range.

```console
cad-cli matching-document preview [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` |  |

### Options

| Option | Description |
|---|---|
| `--sheet-name <SHEET_NAME>` |  |
| `--range <RANGE>` |  |

### Examples

Preview a document:

```console
cad-cli --output json matching-document preview 00000000-0000-0000-0000-000000000001
```
