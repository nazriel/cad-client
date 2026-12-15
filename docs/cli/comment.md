# cad-cli comment

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage record comments.

```console
cad-cli comment [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`get`](#cad-cli-comment-get) | Get a comment by ID |
| [`read-record`](#cad-cli-comment-read-record) | Read a record's comment from JSON --input <file\|->; returns null if absent |
| [`create`](#cad-cli-comment-create) | Create a comment from JSON --input <file\|-> |
| [`create-batch`](#cad-cli-comment-create-batch) | Create comments from a JSON batch --input <file\|-> |
| [`update`](#cad-cli-comment-update) | Replace comment text from JSON --input <file\|-> |
| [`delete`](#cad-cli-comment-delete) | Delete a comment after confirmation |
| [`delete-record`](#cad-cli-comment-delete-record) | Delete a record's comment after confirmation, using JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli comment get

Get a comment by ID.

```console
cad-cli comment get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get a comment by ID:

```console
cad-cli --output json comment get 00000000-0000-0000-0000-000000000001
```

## cad-cli comment read-record

Read a record's comment from JSON --input <file|->; returns null if absent.

```console
cad-cli comment read-record [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Read a record's comment:

```console
cad-cli --output json comment read-record --input record.json
```

## cad-cli comment create

Create a comment from JSON --input <file|->.

```console
cad-cli comment create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a comment:

```console
cad-cli --output json comment create --input comment.json
```

## cad-cli comment create-batch

Create comments from a JSON batch --input <file|->.

```console
cad-cli comment create-batch [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create comments in a batch:

```console
cad-cli --output json comment create-batch --input comments.json
```

## cad-cli comment update

Replace comment text from JSON --input <file|->.

```console
cad-cli comment update [OPTIONS] --input <INPUT> <ID>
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

Replace comment text:

```console
cad-cli --output json comment update 00000000-0000-0000-0000-000000000001 --input content.json
```

## cad-cli comment delete

Delete a comment after confirmation.

```console
cad-cli comment delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete a comment:

```console
cad-cli --output json comment delete 00000000-0000-0000-0000-000000000001 --yes
```

## cad-cli comment delete-record

Delete a record's comment after confirmation, using JSON --input <file|->.

```console
cad-cli comment delete-record [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Delete a record's comment:

```console
cad-cli --output json comment delete-record --input record.json --yes
```
