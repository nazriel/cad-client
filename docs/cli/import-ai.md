# cad-cli import-ai

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Inspect and initialize import AI extraction.

```console
cad-cli import-ai [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`extraction`](#cad-cli-import-ai-extraction) | Read AI extraction results |
| [`entry-measurements`](#cad-cli-import-ai-entry-measurements) | List AI entry-to-measurement links |
| [`initialize`](#cad-cli-import-ai-initialize) | Initialize AI extraction |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import-ai extraction

Read AI extraction results.

```console
cad-cli import-ai extraction [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Import ID. |

### Options

| Option | Description |
|---|---|
| `--document-id <DOCUMENT_ID>` | Optional source document ID. |

### Examples

Read AI extraction results:

```console
cad-cli --output json import-ai extraction 00000000-0000-0000-0000-000000000001
```

## cad-cli import-ai entry-measurements

List AI entry-to-measurement links.

```console
cad-cli import-ai entry-measurements [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List entry-to-measurement links:

```console
cad-cli --output json import-ai entry-measurements 00000000-0000-0000-0000-000000000001
```

## cad-cli import-ai initialize

Initialize AI extraction.

```console
cad-cli import-ai initialize [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Initialize AI extraction:

```console
cad-cli --output json import-ai initialize 00000000-0000-0000-0000-000000000001
```
