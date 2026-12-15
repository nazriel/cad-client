# cad-cli document

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Upload and download supporting documents.

```console
cad-cli document [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`get`](#cad-cli-document-get) | Get document metadata by ID |
| [`list`](#cad-cli-document-list) | List documents for a record from JSON --input <file\|-> |
| [`link`](#cad-cli-document-link) | Link a document to records from JSON --input <file\|-> |
| [`unlink`](#cad-cli-document-unlink) | Unlink a document from records after confirmation; this can delete the document |
| [`upload`](#cad-cli-document-upload) | Stream a local file to CAD object storage |
| [`download`](#cad-cli-document-download) | Download a document using a presigned storage URL |

Every command also accepts the [global options](README.md#global-options).

## cad-cli document get

Get document metadata by ID.

```console
cad-cli document get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read document metadata:

```console
cad-cli --output json document get 00000000-0000-0000-0000-000000000001
```

## cad-cli document list

List documents for a record from JSON --input <file|->.

```console
cad-cli document list [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

List documents attached to a record:

```console
cad-cli --output json document list --input record.json
```

## cad-cli document link

Link a document to records from JSON --input <file|->.

```console
cad-cli document link [OPTIONS] --input <INPUT> <ID>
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

Link a document to records:

```console
cad-cli --output json document link 00000000-0000-0000-0000-000000000001 --input records.json
```

## cad-cli document unlink

Unlink a document from records after confirmation; this can delete the document.

```console
cad-cli document unlink [OPTIONS] --input <INPUT> <ID>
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

Unlink a document from records:

```console
cad-cli --output json document unlink 00000000-0000-0000-0000-000000000001 --input records.json --yes
```

## cad-cli document upload

Stream a local file to CAD object storage.

```console
cad-cli document upload [OPTIONS] --file <FILE>
```

### Options

| Option | Description |
|---|---|
| `--file <FILE>` | Required. Local file to stream to object storage. |
| `--input <INPUT>` | Optional metadata JSON: contentType, recordIds, and recordModel. Filename, size, and company are set automatically. |

### Examples

Upload a file and print the new document ID:

```console
cad-cli document upload --file invoice.pdf
```

Upload a file with extra document metadata:

```console
cad-cli document upload --file invoice.pdf --input metadata.json
```

## cad-cli document download

Download a document using a presigned storage URL.

```console
cad-cli document download [OPTIONS] --out <OUT> <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the document. |

### Options

| Option | Description |
|---|---|
| `--out <OUT>` | Required. File to write the document to. |
| `--force` | Replace the --out file if it already exists. |

### Examples

Download a document to a new file:

```console
cad-cli document download 00000000-0000-0000-0000-000000000001 --out invoice.pdf
```

Replace the file if it already exists:

```console
cad-cli document download 00000000-0000-0000-0000-000000000001 --out invoice.pdf --force
```
