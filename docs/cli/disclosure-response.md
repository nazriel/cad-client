# cad-cli disclosure-response

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage disclosure responses.

```console
cad-cli disclosure-response [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-disclosure-response-list) | List disclosure responses |
| [`get`](#cad-cli-disclosure-response-get) | Get one disclosure response |
| [`update`](#cad-cli-disclosure-response-update) | Update from ID-free JSON --input <file\|-> |

Every command also accepts the [global options](README.md#global-options).

## cad-cli disclosure-response list

List disclosure responses.

```console
cad-cli disclosure-response list [OPTIONS]
```

### Examples

List disclosure responses:

```console
cad-cli --output json disclosure-response list
```

## cad-cli disclosure-response get

Get one disclosure response.

```console
cad-cli disclosure-response get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Get one resource:

```console
cad-cli --output json disclosure-response get 00000000-0000-0000-0000-000000000001
```

## cad-cli disclosure-response update

Update from ID-free JSON --input <file|->.

```console
cad-cli disclosure-response update [OPTIONS] --input <INPUT> <ID>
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

Update from JSON:

```console
cad-cli --output json disclosure-response update 00000000-0000-0000-0000-000000000001 --input input.json
```
