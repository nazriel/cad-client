# cad-cli inventory-line

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Read and mutate inventory lines.

```console
cad-cli inventory-line [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-inventory-line-list) | List inventory lines using dynamic filters and sorting |
| [`get`](#cad-cli-inventory-line-get) | Get one inventory line |
| [`create`](#cad-cli-inventory-line-create) | Create an inventory line from JSON input |
| [`patch`](#cad-cli-inventory-line-patch) | Partially update an inventory line from JSON input |
| [`reactivate`](#cad-cli-inventory-line-reactivate) | Reactivate a soft-deleted inventory line |
| [`duplicate`](#cad-cli-inventory-line-duplicate) | Duplicate an inventory line |
| [`remove-status`](#cad-cli-inventory-line-remove-status) | Remove status code 2 from an inventory line |
| [`patch-batch`](#cad-cli-inventory-line-patch-batch) | Apply a batch of patches from JSON --input <file\|-> |
| [`set-status`](#cad-cli-inventory-line-set-status) | Change selected inventory-line statuses from JSON --input <file\|->; deletion requires confirmation |
| [`emission-details`](#cad-cli-inventory-line-emission-details) | Read calculated emission details |
| [`lifecycle-cache`](#cad-cli-inventory-line-lifecycle-cache) | Read the life-cycle cache |
| [`counts`](#cad-cli-inventory-line-counts) | Count attachments and comments for IDs from JSON --input <file\|-> |
| [`delete`](#cad-cli-inventory-line-delete) | Delete an inventory line |

Every command also accepts the [global options](README.md#global-options).

## cad-cli inventory-line list

List inventory lines using dynamic filters and sorting.

```console
cad-cli inventory-line list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | Page to fetch, starting at 1. Default: `1`. |
| `--limit <LIMIT>` | Lines per page, at most 250. Default: `100`. |
| `--filter <FILTER>` | Filter in `attribute_operator=value` form, e.g. `country_inList=PL,DE`; repeat as needed. |
| `--sort <SORT>` | Sort in `attribute_asc` or `attribute_desc` form, e.g. `date_desc`; repeat as needed. |

### Examples

List the first 100 inventory lines:

```console
cad-cli inventory-line list
```

Fetch the second page of 250 lines:

```console
cad-cli inventory-line list --page 2 --limit 250
```

Keep lines from Poland or Germany, newest first:

```console
cad-cli inventory-line list --filter country_inList=PL,DE --sort date_desc
```

## cad-cli inventory-line get

Get one inventory line.

```console
cad-cli inventory-line get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Show one inventory line:

```console
cad-cli inventory-line get 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line create

Create an inventory line from JSON input.

```console
cad-cli inventory-line create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create an inventory line from a file:

```console
cad-cli inventory-line create --input line.json
```

## cad-cli inventory-line patch

Partially update an inventory line from JSON input.

```console
cad-cli inventory-line patch [OPTIONS] --input <INPUT> <ID>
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

Change only the fields present in the file:

```console
cad-cli inventory-line patch 00000000-0000-0000-0000-000000000001 --input changes.json
```

## cad-cli inventory-line reactivate

Reactivate a soft-deleted inventory line.

```console
cad-cli inventory-line reactivate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Reactivate an inventory line:

```console
cad-cli --output json inventory-line reactivate 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line duplicate

Duplicate an inventory line.

```console
cad-cli inventory-line duplicate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Duplicate an inventory line:

```console
cad-cli --output json inventory-line duplicate 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line remove-status

Remove status code 2 from an inventory line.

```console
cad-cli inventory-line remove-status [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Remove status code 2:

```console
cad-cli --output json inventory-line remove-status 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line patch-batch

Apply a batch of patches from JSON --input <file|->.

```console
cad-cli inventory-line patch-batch [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Patch inventory lines:

```console
cad-cli --output json inventory-line patch-batch --input patches.json
```

## cad-cli inventory-line set-status

Change selected inventory-line statuses from JSON --input <file|->; deletion requires confirmation.

```console
cad-cli inventory-line set-status [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Change selected inventory-line statuses:

```console
cad-cli --output json inventory-line set-status --input status.json --yes
```

## cad-cli inventory-line emission-details

Read calculated emission details.

```console
cad-cli inventory-line emission-details [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read emission details:

```console
cad-cli --output json inventory-line emission-details 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line lifecycle-cache

Read the life-cycle cache.

```console
cad-cli inventory-line lifecycle-cache [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read the lifecycle cache:

```console
cad-cli --output json inventory-line lifecycle-cache 00000000-0000-0000-0000-000000000001
```

## cad-cli inventory-line counts

Count attachments and comments for IDs from JSON --input <file|->.

```console
cad-cli inventory-line counts [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Count attachments and comments:

```console
cad-cli --output json inventory-line counts --input ids.json
```

## cad-cli inventory-line delete

Delete an inventory line.

```console
cad-cli inventory-line delete [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Delete an inventory line after a confirmation prompt:

```console
cad-cli inventory-line delete 00000000-0000-0000-0000-000000000001
```

Delete without prompting, e.g. from a script:

```console
cad-cli inventory-line delete 00000000-0000-0000-0000-000000000001 --yes
```
