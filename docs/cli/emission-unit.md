# cad-cli emission-unit

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

List emission factor units.

```console
cad-cli emission-unit [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-emission-unit-list) | List units for an activity category and optional factor selection |

Every command also accepts the [global options](README.md#global-options).

## cad-cli emission-unit list

List units for an activity category and optional factor selection.

```console
cad-cli emission-unit list [OPTIONS] --activity-category-id <ACTIVITY_CATEGORY_ID>
```

### Options

| Option | Description |
|---|---|
| `--activity-category-id <ACTIVITY_CATEGORY_ID>` | Required. |
| `--keyword <KEYWORD>` |  |
| `--attribute <ATTRIBUTE>` |  |
| `--dataset-version-id <DATASET_VERSION_ID>` |  |

### Examples

List matching units:

```console
cad-cli --output json emission-unit list --activity-category-id 7428a57b-ec02-4cf4-90fe-b8d4df7a234e
```
