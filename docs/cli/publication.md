# cad-cli publication

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor publications.

```console
cad-cli publication [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-publication-list) | List available publication records |

Every command also accepts the [global options](README.md#global-options).

## cad-cli publication list

List available publication records.

```console
cad-cli publication list [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--dataset-version-id <DATASET_VERSION_ID>` |  |

### Examples

List publication records:

```console
cad-cli --output json publication list
```

Filter publications by dataset version:

```console
cad-cli publication list --dataset-version-id 00000000-0000-0000-0000-000000000001
```
