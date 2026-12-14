# cad-cli location

<!-- Generated from the command definitions by `mise run docs:cli`. Do not edit. -->

Resolve a geographic location.

```console
cad-cli location [OPTIONS] <COMMAND>
```

| Command | Description |
|---|---|
| [`lookup`](#cad-cli-location-lookup) | Resolve a search term to coordinates and a label |

Every command also accepts the [global options](README.md#global-options).

## cad-cli location lookup

Resolve a search term to coordinates and a label.

```console
cad-cli location lookup [OPTIONS] <SEARCH_TERM>
```

### Arguments

| Argument | Description |
|---|---|
| `<SEARCH_TERM>` | Location or address to search for. |

### Examples

Resolve a location:

```console
cad-cli --output json location lookup 'Brussels, Belgium'
```
