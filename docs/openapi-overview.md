# OpenAPI coverage overview

This snapshot summarizes the pinned **v2026.11.4** contract: **228 of 324**
non-deprecated operations that accept an API key alone are marked supported
(70.4%). Counts are operations (HTTP method and path), not distinct paths.

The URL module is the first segment after `/api/`; the domain is the first
resource segment after the version. Domains are URL groupings, which may differ
from SDK or CLI names. Parameterized paths group routes whose first resource
segment is a path parameter. Operations across API versions are included.

Coverage is supported operations / eligible operations. `review` counts existing
claims awaiting verification; `blocked` counts documented blockers. Remaining
operations are unmapped or planned. A zero supported count does not mean no code
exists. The synced version lists the baseline against which supported operations
were reviewed; a dash means none in that row is marked supported. It does not
establish live behavior or guarantee that a fingerprint still matches a newer
release. Use the [synchronization workflow](openapi-sync.md) and its report for
current operation-level status and drift.

| URL module | Domain | # endpoints | Coverage | Synced version |
| --- | --- | ---: | --- | --- |
| `/api/accounts/` | companies | 14 | 3/14 (21.4%) | v2026.11.4 |
| `/api/accounts/` | mfa | 4 | 0/4 (0.0%) | — |
| `/api/accounts/` | security | 1 | 0/1 (0.0%) | — |
| `/api/accounts/` | sso-setup | 2 | 0/2 (0.0%) | — |
| `/api/accounts/` | template-companies | 6 | 1/6 (16.7%) | v2026.11.4 |
| `/api/accounts/` | terms-and-conditions | 5 | 0/5 (0.0%) | — |
| `/api/accounts/` | user-roles | 3 | 1/3 (33.3%) | v2026.11.4 |
| `/api/accounts/` | users | 14 | 3/14 (21.4%) | v2026.11.4 |
| `/api/activities/` | activity-categories | 4 | 4/4 (100.0%) | v2026.11.4 |
| `/api/activities/` | activity-groups | 4 | 4/4 (100.0%) | v2026.11.4 |
| `/api/auth/` | machine | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/benchmarks/` | benchmark-results | 1 | 0/1 (0.0%); 1 blocked | — |
| `/api/benchmarks/` | benchmarks | 3 | 3/3 (100.0%) | v2026.11.4 |
| `/api/bulk-matching/` | documents | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/bulk-matching/` | matching-requests | 8 | 8/8 (100.0%) | v2026.11.4 |
| `/api/bulk-matching/` | matching-results | 4 | 4/4 (100.0%) | v2026.11.4 |
| `/api/business-metrics/` | business-metric-values | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/business-metrics/` | business-metrics | 5 | 5/5 (100.0%) | v2026.11.4 |
| `/api/comments/` | comments | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/documents/` | documents | 5 | 5/5 (100.0%) | v2026.11.4 |
| `/api/documents/` | pre-signed-write | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/emission-factors/` | (parameterized paths) | 1 | 0/1 (0.0%) | — |
| `/api/emission-factors/` | attributes | 2 | 1/2 (50.0%); 1 blocked | v2026.11.4 |
| `/api/emission-factors/` | dataset-version-preferences-by-activity | 3 | 0/3 (0.0%) | — |
| `/api/emission-factors/` | dataset-version-publication-associations | 1 | 0/1 (0.0%) | — |
| `/api/emission-factors/` | dataset-versions | 5 | 2/5 (40.0%) | v2026.11.4 |
| `/api/emission-factors/` | datasets | 2 | 1/2 (50.0%) | v2026.11.4 |
| `/api/emission-factors/` | emission-factor-values | 1 | 0/1 (0.0%) | — |
| `/api/emission-factors/` | emission-factors | 13 | 3/13 (23.1%) | v2026.11.4 |
| `/api/emission-factors/` | keywords | 2 | 1/2 (50.0%); 1 blocked | v2026.11.4 |
| `/api/emission-factors/` | publications | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/emission-factors/` | publishers | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/emission-factors/` | units | 2 | 1/2 (50.0%); 1 blocked | v2026.11.4 |
| `/api/entities/` | (parameterized paths) | 1 | 0/1 (0.0%) | — |
| `/api/entities/` | entities | 1 | 0/1 (0.0%) | — |
| `/api/imports/` | imports | 25 | 25/25 (100.0%) | v2026.11.4 |
| `/api/locations/` | location-details | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/measurements/` | formulas | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/measurements/` | inventory-lines | 13 | 13/13 (100.0%) | v2026.11.4 |
| `/api/organizational-units/` | organizational-units | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/product-footprints/` | allocation-keys | 6 | 6/6 (100.0%) | v2026.11.4 |
| `/api/product-footprints/` | inventory-lines | 3 | 3/3 (100.0%) | v2026.11.4 |
| `/api/product-footprints/` | products | 6 | 6/6 (100.0%) | v2026.11.4 |
| `/api/reporting-periods/` | duplication-status | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/reporting-periods/` | reporting-periods | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/reports/` | disclosure-responses | 3 | 3/3 (100.0%) | v2026.11.4 |
| `/api/reports/` | disclosures | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/reports/` | inventory-export | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/reports/` | report-files | 2 | 2/2 (100.0%) | v2026.11.4 |
| `/api/reports/` | report-templates | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/reports/` | reports | 6 | 6/6 (100.0%) | v2026.11.4 |
| `/api/reports/` | themes | 2 | 2/2 (100.0%) | v2026.11.4 |
| `/api/requests/` | request-item-status-count | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/requests/` | request-items | 12 | 12/12 (100.0%) | v2026.11.4 |
| `/api/results/` | business-metric | 2 | 0/2 (0.0%) | — |
| `/api/results/` | dashboard-query | 1 | 0/1 (0.0%) | — |
| `/api/results/` | dashboard-uncertainties | 1 | 0/1 (0.0%) | — |
| `/api/results/` | inventory-pivot | 2 | 0/2 (0.0%) | — |
| `/api/results/` | pivot-query | 1 | 0/1 (0.0%) | — |
| `/api/results/` | pivot-views | 4 | 0/4 (0.0%) | — |
| `/api/risks/` | risk-results | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/risks/` | risk-units | 5 | 5/5 (100.0%) | v2026.11.4 |
| `/api/selections/` | selections | 6 | 0/6 (0.0%) | — |
| `/api/settings/` | system-themes | 2 | 2/2 (100.0%) | v2026.11.4 |
| `/api/settings/` | theme | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/simulations/` | actions | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/simulations/` | groups | 6 | 6/6 (100.0%) | v2026.11.4 |
| `/api/simulations/` | manipulations | 6 | 6/6 (100.0%) | v2026.11.4 |
| `/api/simulations/` | simulations | 7 | 7/7 (100.0%) | v2026.11.4 |
| `/api/snapshots/` | (parameterized paths) | 11 | 0/11 (0.0%) | — |
| `/api/snapshots/` | snapshots | 1 | 0/1 (0.0%) | — |
| `/api/statuses/` | status-groups | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/statuses/` | status-sets | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/statuses/` | statuses | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/tags/` | fields | 4 | 4/4 (100.0%) | v2026.11.4 |
| `/api/tags/` | options | 5 | 5/5 (100.0%) | v2026.11.4 |
| `/api/targets/` | target | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/targets/` | target-sets | 5 | 5/5 (100.0%) | v2026.11.4 |
| `/api/uncertainties/` | uncertainties | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/units/` | unit-classes | 1 | 1/1 (100.0%) | v2026.11.4 |
| `/api/units/` | units | 5 | 5/5 (100.0%) | v2026.11.4 |
