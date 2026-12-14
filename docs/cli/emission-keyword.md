# cad-cli emission-keyword

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor keywords.

```console
cad-cli emission-keyword [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-emission-keyword-list) | List available values for an activity category |

Every command also accepts the [global options](README.md#global-options).

## cad-cli emission-keyword list

List available values for an activity category.

```console
cad-cli emission-keyword list [OPTIONS] --activity-category-id <ACTIVITY_CATEGORY_ID>
```

### Options

| Option | Description |
|---|---|
| `--activity-category-id <ACTIVITY_CATEGORY_ID>` | Required. |

### Examples

List available values:

```console
cad-cli --output json emission-keyword list --activity-category-id 7428a57b-ec02-4cf4-90fe-b8d4df7a234e
```
