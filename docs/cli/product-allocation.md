# cad-cli product-allocation

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage product-allocation.

```console
cad-cli product-allocation [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-product-allocation-list) | List inventory-line allocations |
| [`replace`](#cad-cli-product-allocation-replace) | Replace an allocation from JSON input |
| [`patch`](#cad-cli-product-allocation-patch) | Partially update an allocation from JSON input |

Every command also accepts the [global options](README.md#global-options).

## cad-cli product-allocation list

List inventory-line allocations.

```console
cad-cli product-allocation list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | One-based page. Default: `1`. |
| `--limit <LIMIT>` | Page size, at most 250. Default: `25`. |
| `--order <ORDER>` | Platform ordering. |

### Examples

List inventory-line allocations:

```console
cad-cli --output json product-allocation list
```

## cad-cli product-allocation replace

Replace an allocation from JSON input.

```console
cad-cli product-allocation replace [OPTIONS] --input <INPUT> <ID>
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

Replace an allocation:

```console
cad-cli --output json product-allocation replace 00000000-0000-0000-0000-000000000001 --input allocation.json
```

## cad-cli product-allocation patch

Partially update an allocation from JSON input.

```console
cad-cli product-allocation patch [OPTIONS] --input <INPUT> <ID>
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

Partially update an allocation:

```console
cad-cli --output json product-allocation patch 00000000-0000-0000-0000-000000000001 --input patch.json
```
