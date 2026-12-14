# cad-cli import

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage import records and processing status.

```console
cad-cli import [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-import-list) | List a page of imports |
| [`get`](#cad-cli-import-get) | Get an import by ID |
| [`status`](#cad-cli-import-status) | Read current processing status |
| [`create`](#cad-cli-import-create) | Create an import from JSON --input <file\|-> |
| [`update`](#cad-cli-import-update) | Partially update an import from JSON --input <file\|-> |
| [`create-draft`](#cad-cli-import-create-draft) | Create draft entries for an import |
| [`link-measurements`](#cad-cli-import-link-measurements) | Link measurements from JSON --input <file\|-> |
| [`finalize`](#cad-cli-import-finalize) | Finalize an import after confirmation, using JSON options |

Every command also accepts the [global options](README.md#global-options).

## cad-cli import list

List a page of imports.

```console
cad-cli import list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page number. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform-native ordering expression. |

### Examples

List a page of imports:

```console
cad-cli --output json import list --page 1 --limit 25
```

## cad-cli import get

Get an import by ID.

```console
cad-cli import get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read an import:

```console
cad-cli --output json import get 00000000-0000-0000-0000-000000000001
```

## cad-cli import status

Read current processing status.

```console
cad-cli import status [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read import status:

```console
cad-cli --output json import status 00000000-0000-0000-0000-000000000001
```

## cad-cli import create

Create an import from JSON --input <file|->.

```console
cad-cli import create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create an import:

```console
cad-cli --output json import create --input import.json
```

## cad-cli import update

Partially update an import from JSON --input <file|->.

```console
cad-cli import update [OPTIONS] --input <INPUT> <ID>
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

Partially update an import:

```console
cad-cli --output json import update 00000000-0000-0000-0000-000000000001 --input patch.json
```

## cad-cli import create-draft

Create draft entries for an import.

```console
cad-cli import create-draft [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Create draft entries:

```console
cad-cli --output json import create-draft 00000000-0000-0000-0000-000000000001
```

## cad-cli import link-measurements

Link measurements from JSON --input <file|->.

```console
cad-cli import link-measurements [OPTIONS] --input <INPUT> <ID>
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

Link existing measurements:

```console
cad-cli --output json import link-measurements 00000000-0000-0000-0000-000000000001 --input measurements.json
```

## cad-cli import finalize

Finalize an import after confirmation, using JSON options.

```console
cad-cli import finalize [OPTIONS] --input <INPUT> <ID>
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

Finalize an import:

```console
cad-cli --output json import finalize 00000000-0000-0000-0000-000000000001 --input finalize.json --yes
```
