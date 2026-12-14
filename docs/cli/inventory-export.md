# cad-cli inventory-export

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Fetch cursor-paginated inventory exports.

```console
cad-cli inventory-export [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-inventory-export-list) | Fetch a cursor-paginated inventory export from JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli inventory-export list

Fetch a cursor-paginated inventory export from JSON --input <file|->.

```console
cad-cli inventory-export list [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Fetch one export page using JSON filters:

```console
cad-cli --output json inventory-export list --input filters.json
```
