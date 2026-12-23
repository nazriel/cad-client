# cad-cli schema

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Print a machine-readable schema for a CLI resource.

```console
cad-cli schema [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`list`](#cad-cli-schema-list) | List resources with schemas available from this CLI |
| [`activity-category`](#cad-cli-schema-activity-category) | Print the CLI schema for company activity categories |
| [`activity-group`](#cad-cli-schema-activity-group) | Print the CLI schema for company activity groups |
| [`company`](#cad-cli-schema-company) | Print the CLI schema for session-level companies |
| [`company-template`](#cad-cli-schema-company-template) | Print the CLI schema for reusable session-level company templates |
| [`user`](#cad-cli-schema-user) | Print the CLI schema for users |
| [`custom-field`](#cad-cli-schema-custom-field) | Print the CLI schema for custom fields |
| [`custom-option`](#cad-cli-schema-custom-option) | Print the CLI schema for custom options |
| [`request-item`](#cad-cli-schema-request-item) | Print the CLI schema for data request items |
| [`benchmark`](#cad-cli-schema-benchmark) | Print the CLI schema for the singleton company benchmark |
| [`business-metric`](#cad-cli-schema-business-metric) | Print the CLI schema for business metrics |
| [`business-metric-value`](#cad-cli-schema-business-metric-value) | Print the CLI schema for business metric values |
| [`reporting-period`](#cad-cli-schema-reporting-period) | Print the CLI schema for company reporting periods |
| [`report`](#cad-cli-schema-report) | Print the CLI schema for reports |
| [`disclosure`](#cad-cli-schema-disclosure) | Print the CLI schema for disclosures |
| [`disclosure-response`](#cad-cli-schema-disclosure-response) | Print the CLI schema for disclosure responses |
| [`report-file`](#cad-cli-schema-report-file) | Print the CLI schema for report files |
| [`report-template`](#cad-cli-schema-report-template) | Print the CLI schema for report templates |
| [`report-theme`](#cad-cli-schema-report-theme) | Print the CLI schema for report themes |
| [`inventory-export`](#cad-cli-schema-inventory-export) | Print the CLI schema for inventory exports |
| [`import`](#cad-cli-schema-import) | Print the CLI schema for imports |
| [`import-column-mapping`](#cad-cli-schema-import-column-mapping) | Print the CLI schema for import column mappings |
| [`import-ai`](#cad-cli-schema-import-ai) | Print the CLI schema for import AI extraction |
| [`import-preview`](#cad-cli-schema-import-preview) | Print the CLI schema for import previews |
| [`import-sheet-mapping`](#cad-cli-schema-import-sheet-mapping) | Print the CLI schema for import sheet mappings |
| [`import-value-mapping`](#cad-cli-schema-import-value-mapping) | Print the CLI schema for import value mappings |
| [`target`](#cad-cli-schema-target) | Print the CLI schema for company targets |
| [`target-set`](#cad-cli-schema-target-set) | Print the CLI schema for the company target set |
| [`unit`](#cad-cli-schema-unit) | Print the CLI schema for units |
| [`product`](#cad-cli-schema-product) | Print the CLI schema for product |
| [`allocation-key`](#cad-cli-schema-allocation-key) | Print the CLI schema for allocation-key |
| [`product-allocation`](#cad-cli-schema-product-allocation) | Print the CLI schema for product-allocation |
| [`risk-unit`](#cad-cli-schema-risk-unit) | Print the CLI schema for risk-unit |
| [`risk-result`](#cad-cli-schema-risk-result) | Print the CLI schema for risk-result |
| [`system-theme`](#cad-cli-schema-system-theme) | Print the CLI schema for system-theme |
| [`theme`](#cad-cli-schema-theme) | Print the CLI schema for theme |
| [`comment`](#cad-cli-schema-comment) | Print the CLI schema for comments |
| [`document`](#cad-cli-schema-document) | Print the CLI schema for documents |
| [`formula`](#cad-cli-schema-formula) | Print the CLI schema for formulas |
| [`inventory-line`](#cad-cli-schema-inventory-line) | Print the CLI schema for inventory lines |
| [`location`](#cad-cli-schema-location) | Print the CLI schema for location lookup |
| [`emission-keyword`](#cad-cli-schema-emission-keyword) | Print the emission keyword schema |
| [`emission-factor`](#cad-cli-schema-emission-factor) | Print the emission factor schema |
| [`dataset`](#cad-cli-schema-dataset) | Print the dataset schema |
| [`dataset-version`](#cad-cli-schema-dataset-version) | Print the dataset version schema |
| [`publisher`](#cad-cli-schema-publisher) | Print the publisher schema |
| [`publication`](#cad-cli-schema-publication) | Print the publication schema |
| [`emission-unit`](#cad-cli-schema-emission-unit) | Print the emission unit schema |
| [`matching-request`](#cad-cli-schema-matching-request) | Print matching request schema |
| [`matching-result`](#cad-cli-schema-matching-result) | Print matching result schema |
| [`matching-document`](#cad-cli-schema-matching-document) | Print matching document schema |
| [`emission-attribute`](#cad-cli-schema-emission-attribute) | Print the emission attribute schema |
| [`unit-class`](#cad-cli-schema-unit-class) | Print the CLI schema for unit classes |
| [`uncertainty`](#cad-cli-schema-uncertainty) | Print the CLI schema for uncertainties |
| [`status`](#cad-cli-schema-status) | Print the CLI schema for company statuses |
| [`simulation`](#cad-cli-schema-simulation) | Print the CLI schema for simulations |
| [`simulation-action`](#cad-cli-schema-simulation-action) | Print the CLI schema for simulation actions |
| [`simulation-group`](#cad-cli-schema-simulation-group) | Print the CLI schema for simulation groups |
| [`simulation-manipulation`](#cad-cli-schema-simulation-manipulation) | Print the CLI schema for simulation manipulations |
| [`status-group`](#cad-cli-schema-status-group) | Print the CLI schema for company status groups |
| [`status-set`](#cad-cli-schema-status-set) | Print the CLI schema for company status sets |
| [`organizational-unit`](#cad-cli-schema-organizational-unit) | Print the CLI schema for company organizational units |

Every command also accepts the [global options](README.md#global-options).

## cad-cli schema list

List resources with schemas available from this CLI.

```console
cad-cli schema list [OPTIONS]
```

### Examples

List the resources that have a CLI schema:

```console
cad-cli schema list
```

## cad-cli schema activity-category

Print the CLI schema for company activity categories.

```console
cad-cli schema activity-category [OPTIONS]
```

### Examples

Print the activity-category command contract:

```console
cad-cli schema activity-category
```

## cad-cli schema activity-group

Print the CLI schema for company activity groups.

```console
cad-cli schema activity-group [OPTIONS]
```

### Examples

Print the activity-group command contract:

```console
cad-cli schema activity-group
```

## cad-cli schema company

Print the CLI schema for session-level companies.

```console
cad-cli schema company [OPTIONS]
```

### Examples

Print the company command contract:

```console
cad-cli schema company
```

## cad-cli schema company-template

Print the CLI schema for reusable session-level company templates.

```console
cad-cli schema company-template [OPTIONS]
```

### Examples

Print the company-template command contract:

```console
cad-cli schema company-template
```

## cad-cli schema user

Print the CLI schema for users.

```console
cad-cli schema user [OPTIONS]
```

### Examples

Print the user command contract:

```console
cad-cli schema user
```

## cad-cli schema custom-field

Print the CLI schema for custom fields.

```console
cad-cli schema custom-field [OPTIONS]
```

### Examples

Print the custom-field command contract:

```console
cad-cli schema custom-field
```

## cad-cli schema custom-option

Print the CLI schema for custom options.

```console
cad-cli schema custom-option [OPTIONS]
```

### Examples

Print the custom-option command contract:

```console
cad-cli schema custom-option
```

## cad-cli schema request-item

Print the CLI schema for data request items.

```console
cad-cli schema request-item [OPTIONS]
```

### Examples

Print the request-item command contract:

```console
cad-cli schema request-item
```

## cad-cli schema benchmark

Print the CLI schema for the singleton company benchmark.

```console
cad-cli schema benchmark [OPTIONS]
```

### Examples

Save the benchmark command contract for an automation or LLM client:

```console
cad-cli schema benchmark > benchmark-cli-schema.json
```

## cad-cli schema business-metric

Print the CLI schema for business metrics.

```console
cad-cli schema business-metric [OPTIONS]
```

### Examples

Print the business-metric command contract:

```console
cad-cli schema business-metric
```

## cad-cli schema business-metric-value

Print the CLI schema for business metric values.

```console
cad-cli schema business-metric-value [OPTIONS]
```

### Examples

Print the business-metric-value command contract:

```console
cad-cli schema business-metric-value
```

## cad-cli schema reporting-period

Print the CLI schema for company reporting periods.

```console
cad-cli schema reporting-period [OPTIONS]
```

### Examples

Print the reporting-period command contract:

```console
cad-cli schema reporting-period
```

## cad-cli schema report

Print the CLI schema for reports.

```console
cad-cli schema report [OPTIONS]
```

### Examples

Print the report command contract:

```console
cad-cli schema report
```

## cad-cli schema disclosure

Print the CLI schema for disclosures.

```console
cad-cli schema disclosure [OPTIONS]
```

### Examples

Print the disclosure command contract:

```console
cad-cli schema disclosure
```

## cad-cli schema disclosure-response

Print the CLI schema for disclosure responses.

```console
cad-cli schema disclosure-response [OPTIONS]
```

### Examples

Print the disclosure-response command contract:

```console
cad-cli schema disclosure-response
```

## cad-cli schema report-file

Print the CLI schema for report files.

```console
cad-cli schema report-file [OPTIONS]
```

### Examples

Print the report-file command contract:

```console
cad-cli schema report-file
```

## cad-cli schema report-template

Print the CLI schema for report templates.

```console
cad-cli schema report-template [OPTIONS]
```

### Examples

Print the report-template command contract:

```console
cad-cli schema report-template
```

## cad-cli schema report-theme

Print the CLI schema for report themes.

```console
cad-cli schema report-theme [OPTIONS]
```

### Examples

Print the report-theme command contract:

```console
cad-cli schema report-theme
```

## cad-cli schema inventory-export

Print the CLI schema for inventory exports.

```console
cad-cli schema inventory-export [OPTIONS]
```

### Examples

Print the inventory-export command contract:

```console
cad-cli schema inventory-export
```

## cad-cli schema import

Print the CLI schema for imports.

```console
cad-cli schema import [OPTIONS]
```

### Examples

Print the import command contract:

```console
cad-cli schema import
```

## cad-cli schema import-column-mapping

Print the CLI schema for import column mappings.

```console
cad-cli schema import-column-mapping [OPTIONS]
```

### Examples

Print the import column-mapping contract:

```console
cad-cli schema import-column-mapping
```

## cad-cli schema import-ai

Print the CLI schema for import AI extraction.

```console
cad-cli schema import-ai [OPTIONS]
```

### Examples

Print the import AI extraction contract:

```console
cad-cli schema import-ai
```

## cad-cli schema import-preview

Print the CLI schema for import previews.

```console
cad-cli schema import-preview [OPTIONS]
```

### Examples

Print the import preview contract:

```console
cad-cli schema import-preview
```

## cad-cli schema import-sheet-mapping

Print the CLI schema for import sheet mappings.

```console
cad-cli schema import-sheet-mapping [OPTIONS]
```

### Examples

Print the import sheet-mapping contract:

```console
cad-cli schema import-sheet-mapping
```

## cad-cli schema import-value-mapping

Print the CLI schema for import value mappings.

```console
cad-cli schema import-value-mapping [OPTIONS]
```

### Examples

Print the import value-mapping contract:

```console
cad-cli schema import-value-mapping
```

## cad-cli schema target

Print the CLI schema for company targets.

```console
cad-cli schema target [OPTIONS]
```

### Examples

Print the target command contract:

```console
cad-cli schema target
```

## cad-cli schema target-set

Print the CLI schema for the company target set.

```console
cad-cli schema target-set [OPTIONS]
```

### Examples

Print the target-set command contract:

```console
cad-cli schema target-set
```

## cad-cli schema unit

Print the CLI schema for units.

```console
cad-cli schema unit [OPTIONS]
```

### Examples

Print the unit command contract:

```console
cad-cli schema unit
```

## cad-cli schema product

Print the CLI schema for product.

```console
cad-cli schema product [OPTIONS]
```

### Examples

Print the product schema:

```console
cad-cli schema product
```

## cad-cli schema allocation-key

Print the CLI schema for allocation-key.

```console
cad-cli schema allocation-key [OPTIONS]
```

### Examples

Print the allocation-key schema:

```console
cad-cli schema allocation-key
```

## cad-cli schema product-allocation

Print the CLI schema for product-allocation.

```console
cad-cli schema product-allocation [OPTIONS]
```

### Examples

Print the product-allocation schema:

```console
cad-cli schema product-allocation
```

## cad-cli schema risk-unit

Print the CLI schema for risk-unit.

```console
cad-cli schema risk-unit [OPTIONS]
```

### Examples

Print the risk-unit schema:

```console
cad-cli schema risk-unit
```

## cad-cli schema risk-result

Print the CLI schema for risk-result.

```console
cad-cli schema risk-result [OPTIONS]
```

### Examples

Print the risk-result schema:

```console
cad-cli schema risk-result
```

## cad-cli schema system-theme

Print the CLI schema for system-theme.

```console
cad-cli schema system-theme [OPTIONS]
```

### Examples

Print the system-theme schema:

```console
cad-cli schema system-theme
```

## cad-cli schema theme

Print the CLI schema for theme.

```console
cad-cli schema theme [OPTIONS]
```

### Examples

Print the theme schema:

```console
cad-cli schema theme
```

## cad-cli schema comment

Print the CLI schema for comments.

```console
cad-cli schema comment [OPTIONS]
```

### Examples

Print the comment schema:

```console
cad-cli schema comment
```

## cad-cli schema document

Print the CLI schema for documents.

```console
cad-cli schema document [OPTIONS]
```

### Examples

Print the document schema:

```console
cad-cli schema document
```

## cad-cli schema formula

Print the CLI schema for formulas.

```console
cad-cli schema formula [OPTIONS]
```

### Examples

Print the formula schema:

```console
cad-cli schema formula
```

## cad-cli schema inventory-line

Print the CLI schema for inventory lines.

```console
cad-cli schema inventory-line [OPTIONS]
```

### Examples

Print the inventory-line schema:

```console
cad-cli schema inventory-line
```

## cad-cli schema location

Print the CLI schema for location lookup.

```console
cad-cli schema location [OPTIONS]
```

### Examples

Print the location lookup contract:

```console
cad-cli schema location
```

## cad-cli schema emission-keyword

Print the emission keyword schema.

```console
cad-cli schema emission-keyword [OPTIONS]
```

### Examples

Print the keyword contract:

```console
cad-cli schema emission-keyword
```

## cad-cli schema emission-factor

Print the emission factor schema.

```console
cad-cli schema emission-factor [OPTIONS]
```

### Examples

Print the factor contract:

```console
cad-cli schema emission-factor
```

## cad-cli schema dataset

Print the dataset schema.

```console
cad-cli schema dataset [OPTIONS]
```

### Examples

Print the dataset contract:

```console
cad-cli schema dataset
```

## cad-cli schema dataset-version

Print the dataset version schema.

```console
cad-cli schema dataset-version [OPTIONS]
```

### Examples

Print the dataset version contract:

```console
cad-cli schema dataset-version
```

## cad-cli schema publisher

Print the publisher schema.

```console
cad-cli schema publisher [OPTIONS]
```

### Examples

Print the publisher contract:

```console
cad-cli schema publisher
```

## cad-cli schema publication

Print the publication schema.

```console
cad-cli schema publication [OPTIONS]
```

### Examples

Print the publication contract:

```console
cad-cli schema publication
```

## cad-cli schema emission-unit

Print the emission unit schema.

```console
cad-cli schema emission-unit [OPTIONS]
```

### Examples

Print the emission unit contract:

```console
cad-cli schema emission-unit
```

## cad-cli schema matching-request

Print matching request schema.

```console
cad-cli schema matching-request [OPTIONS]
```

### Examples

Print the matching request contract:

```console
cad-cli schema matching-request
```

## cad-cli schema matching-result

Print matching result schema.

```console
cad-cli schema matching-result [OPTIONS]
```

### Examples

Print the matching result contract:

```console
cad-cli schema matching-result
```

## cad-cli schema matching-document

Print matching document schema.

```console
cad-cli schema matching-document [OPTIONS]
```

### Examples

Print the matching document contract:

```console
cad-cli schema matching-document
```

## cad-cli schema emission-attribute

Print the emission attribute schema.

```console
cad-cli schema emission-attribute [OPTIONS]
```

### Examples

Print the attribute contract:

```console
cad-cli schema emission-attribute
```

## cad-cli schema unit-class

Print the CLI schema for unit classes.

```console
cad-cli schema unit-class [OPTIONS]
```

### Examples

Print the unit-class command contract:

```console
cad-cli schema unit-class
```

## cad-cli schema uncertainty

Print the CLI schema for uncertainties.

```console
cad-cli schema uncertainty [OPTIONS]
```

### Examples

Print the uncertainty command contract:

```console
cad-cli schema uncertainty
```

## cad-cli schema status

Print the CLI schema for company statuses.

```console
cad-cli schema status [OPTIONS]
```

### Examples

Print the status command contract:

```console
cad-cli schema status
```

## cad-cli schema simulation

Print the CLI schema for simulations.

```console
cad-cli schema simulation [OPTIONS]
```

### Examples

Print the simulation command contract:

```console
cad-cli schema simulation
```

## cad-cli schema simulation-action

Print the CLI schema for simulation actions.

```console
cad-cli schema simulation-action [OPTIONS]
```

### Examples

Print the simulation-action command contract:

```console
cad-cli schema simulation-action
```

## cad-cli schema simulation-group

Print the CLI schema for simulation groups.

```console
cad-cli schema simulation-group [OPTIONS]
```

### Examples

Print the simulation-group command contract:

```console
cad-cli schema simulation-group
```

## cad-cli schema simulation-manipulation

Print the CLI schema for simulation manipulations.

```console
cad-cli schema simulation-manipulation [OPTIONS]
```

### Examples

Print the simulation-manipulation command contract:

```console
cad-cli schema simulation-manipulation
```

## cad-cli schema status-group

Print the CLI schema for company status groups.

```console
cad-cli schema status-group [OPTIONS]
```

### Examples

Print the status-group command contract:

```console
cad-cli schema status-group
```

## cad-cli schema status-set

Print the CLI schema for company status sets.

```console
cad-cli schema status-set [OPTIONS]
```

### Examples

Print the status-set command contract:

```console
cad-cli schema status-set
```

## cad-cli schema organizational-unit

Print the CLI schema for company organizational units.

```console
cad-cli schema organizational-unit [OPTIONS]
```

### Examples

Print the organizational-unit command contract:

```console
cad-cli schema organizational-unit
```
