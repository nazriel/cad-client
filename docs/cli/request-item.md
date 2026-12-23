# cad-cli request-item

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage company data requests.

```console
cad-cli request-item [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-request-item-list) | List one page of request items |
| [`get`](#cad-cli-request-item-get) | Read one request item |
| [`create`](#cad-cli-request-item-create) | Create a request item from JSON --input <file\|-> |
| [`update`](#cad-cli-request-item-update) | Replace a request item from JSON --input <file\|-> |
| [`delete`](#cad-cli-request-item-delete) | Delete a request item after confirmation |
| [`email-preview`](#cad-cli-request-item-email-preview) | Return the rendered email preview as a JSON string |
| [`send-emails`](#cad-cli-request-item-send-emails) | Send the request's emails after confirmation |
| [`set-status`](#cad-cli-request-item-set-status) | Change one request's entity status from JSON input |
| [`set-template`](#cad-cli-request-item-set-template) | Set or clear a request's template document from JSON input |
| [`counts`](#cad-cli-request-item-counts) | Count comments and attachments for IDs in JSON input |
| [`autogenerate`](#cad-cli-request-item-autogenerate) | Automatically generate requests after confirmation |
| [`set-status-batch`](#cad-cli-request-item-set-status-batch) | Change entity status for selected requests from JSON input |
| [`status-counts`](#cad-cli-request-item-status-counts) | Count request workflow statuses for a reporting period |

Every command also accepts the [global options](README.md#global-options).

## cad-cli request-item list

List one page of request items.

```console
cad-cli request-item list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |
| `--order <ORDER>` |  |

### Examples

List one page of request items:

```console
cad-cli request-item list --page 1 --limit 25
```

## cad-cli request-item get

Read one request item.

```console
cad-cli request-item get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read a request item:

```console
cad-cli request-item get 00000000-0000-0000-0000-000000000001
```

## cad-cli request-item create

Create a request item from JSON --input <file|->.

```console
cad-cli request-item create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a request item:

```console
cad-cli request-item create --input request.json
```

## cad-cli request-item update

Replace a request item from JSON --input <file|->.

```console
cad-cli request-item update [OPTIONS] --input <INPUT> <ID>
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

Replace a request item:

```console
cad-cli request-item update 00000000-0000-0000-0000-000000000001 --input request.json
```

## cad-cli request-item delete

Delete a request item after confirmation.

```console
cad-cli request-item delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete a request item after confirmation:

```console
cad-cli request-item delete 00000000-0000-0000-0000-000000000001
```

## cad-cli request-item email-preview

Return the rendered email preview as a JSON string.

```console
cad-cli request-item email-preview [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read an email preview:

```console
cad-cli --output json request-item email-preview 00000000-0000-0000-0000-000000000001
```

## cad-cli request-item send-emails

Send the request's emails after confirmation.

```console
cad-cli request-item send-emails [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Send request emails after confirmation:

```console
cad-cli request-item send-emails 00000000-0000-0000-0000-000000000001
```

## cad-cli request-item set-status

Change one request's entity status from JSON input.

```console
cad-cli request-item set-status [OPTIONS] --input <INPUT> <ID>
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

Change a request's entity status:

```console
cad-cli request-item set-status 00000000-0000-0000-0000-000000000001 --input status.json
```

## cad-cli request-item set-template

Set or clear a request's template document from JSON input.

```console
cad-cli request-item set-template [OPTIONS] --input <INPUT> <ID>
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

Change a request's template document:

```console
cad-cli request-item set-template 00000000-0000-0000-0000-000000000001 --input template.json
```

## cad-cli request-item counts

Count comments and attachments for IDs in JSON input.

```console
cad-cli request-item counts [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Count attachments and comments:

```console
cad-cli request-item counts --input ids.json
```

## cad-cli request-item autogenerate

Automatically generate requests after confirmation.

```console
cad-cli request-item autogenerate [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Generate request items after confirmation:

```console
cad-cli request-item autogenerate --input generation.json
```

## cad-cli request-item set-status-batch

Change entity status for selected requests from JSON input.

```console
cad-cli request-item set-status-batch [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Change selected requests' entity status:

```console
cad-cli request-item set-status-batch --input status-batch.json
```

## cad-cli request-item status-counts

Count request workflow statuses for a reporting period.

```console
cad-cli request-item status-counts [OPTIONS] --reporting-period-id <REPORTING_PERIOD_ID>
```

### Options

| Option | Description |
|---|---|
| `--reporting-period-id <REPORTING_PERIOD_ID>` | Required. |

### Examples

Count request workflow statuses:

```console
cad-cli request-item status-counts --reporting-period-id 00000000-0000-0000-0000-000000000001
```
