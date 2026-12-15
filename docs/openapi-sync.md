# OpenAPI synchronization

The goal is to cover every non-deprecated platform operation callable with an
API key in both the SDK and CLI. The published
[release index](https://assets.carbonaltdelete.eu/api-changelog.html) is the
source. The synchronization tool is for development; the delivered CLI never
loads the OpenAPI document.

See the [coverage overview](openapi-overview.md) for a snapshot by URL module
and resource. Run `mise run docs:openapi` to regenerate it. The pre-commit
hook regenerates and stages it from the staged baseline and coverage manifest;
`mise run lint` checks that the overview is current. The pinned snapshot is
downloaded if it is not already available locally.

## Check for changes

```sh
# Inventory and sync status against the pinned baseline
cargo run --locked -p cad-client --example openapi-sync -- report

# Compare the baseline and reviewed operations with the latest release
cargo run --locked -p cad-client --example openapi-sync -- check-latest
```

The baseline's version, source URL and SHA-256 are in `openapi/baseline.json`.
The 1.4 MB snapshot is ignored by Git. Run `cargo run --locked -p cad-client
--example openapi-sync -- fetch` to fetch it to `openapi/openapi_current.json`.
The tool verifies its version and checksum. The checksum detects changes to the
pinned bytes; it does not authenticate the publisher beyond HTTPS. The report
and comparison use the local snapshot if present, or download the pinned version
if absent.

`check-latest` lists added, removed and changed operations and components, then
compares supported operations with their reviewed fingerprints. It is a review
aid, not a breaking-change classifier. It prints findings and exits successfully
even when it finds drift; a scheduled job must inspect its output.

## Review and sync an operation

1. Run `check-latest`, inspect the publisher's changelog and review any relevant
   operation, schema, security and deprecation changes. A `DRIFT` result means
   the contract changed; it does not by itself mean the client is broken.
2. If adopting a newer baseline, update `openapi/baseline.json` with the
   version, URL and SHA-256 from `check-latest`, remove the old local snapshot,
   and run `fetch`. Review the baseline change together with its effects on
   other operations; do not mark them synced just because the baseline changed.
3. Compare the selected operation with its SDK methods and CLI workflows. Make
   any needed changes and run the relevant SDK, CLI and schema tests. Follow
   the domain workflow in [the architecture guide](architecture.md#growth-rules).
4. Generate the fingerprint **from the pinned baseline**, replacing the example
   with the operation being reviewed:

   ```sh
   cargo run --locked -p cad-client --example openapi-sync -- fingerprint 'GET /api/statuses/v1/statuses'
   ```

5. In `openapi/coverage.json`, record the printed version as `syncedVersion` and
   hash as `contractSha256` on the supported operation. Update the `sdk` and
   `cli` mappings as needed. Run `report` again and review the changes before
   committing them.

A command may depend on several operations; review and pin each separately. For
example, `status tree` uses all three status list operations. Its table also
looks up the company name using the company-list operation, whose historical
coverage claim is still marked for review.

## Eligibility and coverage

An operation is eligible when it is not deprecated and at least one security
alternative requires `ApiKey` alone. Operation security overrides top-level
security; an empty list disables inherited security. Operations requiring an
additional authentication scheme are excluded and should be reviewed separately.
Security declarations do not establish which roles, company permissions or
subscriptions are required in practice.

The publisher also uses a `query` operation key outside the standard OpenAPI 3.1
Path Item methods. The inventory recognizes it explicitly; its request details
must be verified before implementation.

`openapi/coverage.json` maps normalized `METHOD /api/path` keys to entries:
Keep entries sorted by URL, then method. For supported entries, list fields in
the order `status`, `sdk`, `cli`, `syncedVersion`, `contractSha256`; review and
blocked entries use `status` followed by `note`. A test checks this layout.

- `supported`: include non-empty `sdk` and `cli` descriptions identifying the
  implementation; verify request/model and CLI behavior with tests. After
  review, record `syncedVersion` and `contractSha256`.
- `review`: an existing claim requiring verification.
- `planned`: eligible work not yet implemented.
- `blocked`: include a `note` explaining the blocker and follow-up.

Unlisted eligible operations are `unmapped`, not implicitly supported. Entries
marked supported that become deprecated or otherwise ineligible are flagged for
review. Historical claims in `docs/api-coverage.md` are not a complete
inventory. OpenAPI path parameter names can differ from implementation paths,
so mappings require human review.

## Interpreting sync status

`syncedVersion` records the release against which the implementation was last
reviewed; `contractSha256` records that operation's contract at that point. A
newer release can still show `CURRENT` when the fingerprint is unchanged.

- `CURRENT`: the fingerprint matches. This does not prove live behavior or
  implementation correctness.
- `DRIFT`: the fingerprint changed and needs review.
- `UNPINNED`: a supported entry lacks a version or fingerprint.
- `INELIGIBLE`: an operation is now deprecated or no longer API-key eligible.
- `REMOVED`: the operation is absent from the compared contract.

The fingerprint includes the operation, OpenAPI version, default schema dialect,
inherited path parameters and servers, effective security, security schemes, and
transitively referenced local
components. Cyclic references are supported. Missing or external references,
and references on path items, stop the check for manual review. Documentation and unrelated security-scheme
changes can also produce drift. Only explicit local `$ref` links are followed;
implicit references such as discriminator mappings need manual review. The
report never updates a pin automatically.

The workflow can eventually be scheduled; baseline updates and client changes
remain reviewable changes. No credentials are needed for discovery or reporting.
