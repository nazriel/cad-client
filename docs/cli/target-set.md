# cad-cli target-set

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage the company's target set.

```console
cad-cli target-set [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`read`](#cad-cli-target-set-read) | Read the company's target set |
| [`create`](#cad-cli-target-set-create) | Create the default target set; fails if one already exists |
| [`update`](#cad-cli-target-set-update) | Update the target set from ID-free JSON --input <file\|-> |
| [`year-range`](#cad-cli-target-set-year-range) | Read the allowed target-year range |

Every command also accepts the [global options](README.md#global-options).

## cad-cli target-set read

Read the company's target set.

```console
cad-cli target-set read [OPTIONS]
```

### Examples

Read the company's target set:

```console
cad-cli --output json target-set read
```

## cad-cli target-set create

Create the default target set; fails if one already exists.

```console
cad-cli target-set create [OPTIONS]
```

### Examples

Create the default target set:

```console
cad-cli --output json target-set create
```

## cad-cli target-set update

Update the target set from ID-free JSON --input <file|->.

```console
cad-cli target-set update [OPTIONS] --input <INPUT>
```

### Options

| Option | Description |
|---|---|
| `--input <INPUT>` | Required. Camel-case JSON input file, or `-` for stdin. |

### Examples

Update the target set from JSON:

```console
cad-cli target-set update --input target-set.json
```

## cad-cli target-set year-range

Read the allowed target-year range.

```console
cad-cli target-set year-range [OPTIONS]
```

### Examples

Read the allowed target-year range:

```console
cad-cli --output json target-set year-range
```
