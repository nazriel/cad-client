# cad-cli status

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List company statuses and view their hierarchy.

```console
cad-cli status [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`tree`](#cad-cli-status-tree) | Resolve status sets, groups and statuses into a hierarchy |
| [`list`](#cad-cli-status-list) | List the company's statuses |

Every command also accepts the [global options](README.md#global-options).

## cad-cli status tree

Resolve status sets, groups and statuses into a hierarchy.

```console
cad-cli status tree [OPTIONS]
```

### Examples

Show the resolved status hierarchy:

```console
cad-cli status tree
```

Print the hierarchy as JSON:

```console
cad-cli --output json status tree
```

## cad-cli status list

List the company's statuses.

```console
cad-cli status list [OPTIONS]
```

### Examples

List company statuses as JSON:

```console
cad-cli --output json status list
```
