# cad-cli risk-result

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Manage risk-result.

```console
cad-cli risk-result [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-risk-result-list) | List calculated results for a reporting period and risk unit |

Every command also accepts the [global options](README.md#global-options).

## cad-cli risk-result list

List calculated results for a reporting period and risk unit.

```console
cad-cli risk-result list [OPTIONS] --reporting-period-id <REPORTING_PERIOD_ID> --risk-unit-id <RISK_UNIT_ID>
```

### Options

| Option | Description |
|---|---|
| `--reporting-period-id <REPORTING_PERIOD_ID>` | Required. Reporting period ID. |
| `--risk-unit-id <RISK_UNIT_ID>` | Required. Risk unit ID. |

### Examples

List results for a reporting period and risk unit:

```console
cad-cli --output json risk-result list --reporting-period-id 00000000-0000-0000-0000-000000000001 --risk-unit-id 00000000-0000-0000-0000-000000000002
```
