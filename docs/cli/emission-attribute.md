# cad-cli emission-attribute

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor attributes.

```console
cad-cli emission-attribute [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-emission-attribute-list) | List available values for an activity category |

Every command also accepts the [global options](README.md#global-options).

## cad-cli emission-attribute list

List available values for an activity category.

```console
cad-cli emission-attribute list [OPTIONS] --activity-category-id <ACTIVITY_CATEGORY_ID>
```

### Options

| Option | Description |
|---|---|
| `--activity-category-id <ACTIVITY_CATEGORY_ID>` | Required. |
| `--keyword <KEYWORD>` |  |
| `--dataset-version-id <DATASET_VERSION_ID>` |  |

### Examples

List available values:

```console
cad-cli --output json emission-attribute list --activity-category-id 7428a57b-ec02-4cf4-90fe-b8d4df7a234e --keyword "Flights - long-haul"
```
