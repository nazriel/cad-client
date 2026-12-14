# cad-cli emission-factor

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor summaries.

```console
cad-cli emission-factor [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list-connected`](#cad-cli-emission-factor-list-connected) | List factors across connected dataset versions |
| [`get`](#cad-cli-emission-factor-get) | Get base data for an emission factor |
| [`values`](#cad-cli-emission-factor-values) | List values for a factor, optionally selecting a dataset version |
| [`list`](#cad-cli-emission-factor-list) | List factor summaries; --similarity uses the deprecated v1 search endpoint |

Every command also accepts the [global options](README.md#global-options).

## cad-cli emission-factor list-connected

List factors across connected dataset versions.

```console
cad-cli emission-factor list-connected [OPTIONS]
```

### Options

| Option | Description |
|---|---|
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |
| `--order <ORDER>` |  |
| `--similarity <SIMILARITY>` | Search by semantic similarity; defaults to `similarity_desc` ordering. |

### Examples

List factors from connected datasets:

```console
cad-cli --output json emission-factor list-connected --page 1 --limit 25
```

Find similar factors across connected datasets:

```console
cad-cli --output json emission-factor list-connected --similarity banana
```

## cad-cli emission-factor get

Get base data for an emission factor.

```console
cad-cli emission-factor get [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` | Identifier of the resource. |

### Examples

Read a factor:

```console
cad-cli --output json emission-factor get 00000000-0000-0000-0000-000000000001
```

## cad-cli emission-factor values

List values for a factor, optionally selecting a dataset version.

```console
cad-cli emission-factor values [OPTIONS] <ID>
```

### Arguments

| Argument | Description |
|---|---|
| `<ID>` |  |

### Options

| Option | Description |
|---|---|
| `--dataset-version-id <DATASET_VERSION_ID>` |  |

### Examples

List a factor's values:

```console
cad-cli --output json emission-factor values 00000000-0000-0000-0000-000000000001
```

## cad-cli emission-factor list

List factor summaries; --similarity uses the deprecated v1 search endpoint.

```console
cad-cli emission-factor list [OPTIONS] --dataset-version-id <DATASET_VERSION_ID>
```

### Options

| Option | Description |
|---|---|
| `--dataset-version-id <DATASET_VERSION_ID>` | Required. |
| `--similarity <SIMILARITY>` | Rank results by similarity to this search text (uses deprecated v1). |
| `--page <PAGE>` | Default: `1`. |
| `--limit <LIMIT>` | Default: `25`. |

### Examples

List factor summaries:

```console
cad-cli --output json emission-factor list --dataset-version-id f99df8c2-81e5-4d6b-8f24-e0d557ebf4d2
```

Find similar factors in a dataset version:

```console
cad-cli --output json emission-factor list --dataset-version-id 0083c8b5-eb47-4565-993d-cf596d1ab961 --similarity banana
```
