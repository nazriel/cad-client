# cad-cli report-file

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List report files and obtain download URLs.

```console
cad-cli report-file [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-report-file-list) | List files for a report ID |
| [`presigned-url`](#cad-cli-report-file-presigned-url) | Get a temporary presigned download URL for a file |

Every command also accepts the [global options](README.md#global-options).

## cad-cli report-file list

List files for a report ID.

```console
cad-cli report-file list [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

List files for a report:

```console
cad-cli --output json report-file list 00000000-0000-0000-0000-000000000001
```

## cad-cli report-file presigned-url

Get a temporary presigned download URL for a file.

```console
cad-cli report-file presigned-url [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Obtain a temporary download URL:

```console
cad-cli --output json report-file presigned-url 00000000-0000-0000-0000-000000000001
```
