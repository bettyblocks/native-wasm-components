# JSONPath

JSONPath component that works similarly to the native function `jsonpath`. It selects the first
value in the data that the JSONPath matches.

The v1 function uses the npm package `jsonpath` 1.1.1. This component uses the crate
`serde_json_path` 0.7.2, which implements RFC 9535.

## Differences from the JavaScript version

The common paths give the same result in both: `$.a.b`, `$.a[0]`, `$..a`, `$.a[*]`, `$['a b']`,
slices, filters such as `$.a[?(@.price > 10)]`, and a path without `$` (`store.book`). Wildcards
select in the same key order as JavaScript. These paths differ:

| Path | v1 (JavaScript) | This component |
|---|---|---|
| `$.a[-1]` | selects nothing | selects the last element |
| `$.a[(@.length-1)]` (script expression) | supported | parse error |
| `$.a.length` | the length of the array | matches nothing |
| `$.0` | supported | parse error, use `$['0']` |

Other differences:

- The error messages are clearer than v1's "obj needs to be an object" and "we need a path".
- The path is trimmed before it is parsed.
- v1 returns the raw value under the selected output name (`text`, `number` or `boolean`). This
  component returns the same raw value as a JSON string in the selected field, and sets no output
  when nothing matches. Like v1, it does not convert the value to the output type.

## Building

Requires rust with target wasm32-wasip2 installed and the `wash` tool for fetching the dependencies and building the component.

run:

```sh
just build
```
