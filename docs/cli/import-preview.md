# cad-cli import-preview

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Inspect import previews and validation issues.

```console
cad-cli import-preview [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`original`](#cad-cli-import-preview-original) | Read original preview data |
| [`mapped`](#cad-cli-import-preview-mapped) | Read a page of mapped preview data |
| [`validation-issues`](#cad-cli-import-preview-validation-issues) | Read validation issues |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import-preview original

Read original preview data.

```console
cad-cli import-preview original [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read the original spreadsheet preview:

```console
cad-cli --output json import-preview original 00000000-0000-0000-0000-000000000001
```

## cad-cli import-preview mapped

Read a page of mapped preview data.

```console
cad-cli import-preview mapped [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Import ID. |

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |

### Examples

Read a page of mapped rows:

```console
cad-cli --output json import-preview mapped 00000000-0000-0000-0000-000000000001 --page 1 --limit 25
```

## cad-cli import-preview validation-issues

Read validation issues.

```console
cad-cli import-preview validation-issues [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read validation issues:

```console
cad-cli --output json import-preview validation-issues 00000000-0000-0000-0000-000000000001
```
