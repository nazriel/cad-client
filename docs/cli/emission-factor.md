# cad-cli emission-factor

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor summaries.

```console
cad-cli emission-factor [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-emission-factor-list) | List a page of factor summaries in a dataset version |

Every command also accepts the [global options](README.md#global-options).

## cad-cli emission-factor list

List a page of factor summaries in a dataset version.

```console
cad-cli emission-factor list [OPTIONS] --dataset-version-id <DATASET_VERSION_ID>
```

### Options

| Option | Description |
|---|---|
| `--dataset-version-id <DATASET_VERSION_ID>` | Required. |
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |

### Examples

List factor summaries:

```console
cad-cli --output json emission-factor list --dataset-version-id f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2
```
