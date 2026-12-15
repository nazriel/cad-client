# cad-cli product

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage product.

```console
cad-cli product [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-product-list) | List a page |
| [`stats`](#cad-cli-product-stats) | List a page of statistics |
| [`create`](#cad-cli-product-create) | Create from JSON input |
| [`update`](#cad-cli-product-update) | Replace from JSON input |
| [`duplicate`](#cad-cli-product-duplicate) | Duplicate a resource |
| [`set-status`](#cad-cli-product-set-status) | Set lifecycle status from JSON input; deletion requires confirmation |

Every command also accepts the [global options](README.md#global-options).

## cad-cli product list

List a page.

```console
cad-cli product list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List resources:

```console
cad-cli --output json product list
```

## cad-cli product stats

List a page of statistics.

```console
cad-cli product stats [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List statistics:

```console
cad-cli --output json product stats
```

## cad-cli product create

Create from JSON input.

```console
cad-cli product create [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Create a resource:

```console
cad-cli --output json product create --input item.json
```

## cad-cli product update

Replace from JSON input.

```console
cad-cli product update [OPTIONS] --input <INPUT> <ID>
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

Replace a resource:

```console
cad-cli --output json product update 00000000-0000-0000-0000-000000000001 --input item.json
```

## cad-cli product duplicate

Duplicate a resource.

```console
cad-cli product duplicate [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Duplicate a resource:

```console
cad-cli --output json product duplicate 00000000-0000-0000-0000-000000000001
```

## cad-cli product set-status

Set lifecycle status from JSON input; deletion requires confirmation.

```console
cad-cli product set-status [OPTIONS] --input <INPUT> <ID>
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

Set the status:

```console
cad-cli --output json product set-status 00000000-0000-0000-0000-000000000001 --input status.json
```
