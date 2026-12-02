# Raise Error

Raise error component that works similarly to the native function `raiseError`. It fails the
action with the given error message.

## Differences from the JavaScript version

None. The v1 native function does `throw new Error(errorMessage)`. This component returns
`Err(errorMessage)`, which fails the step with the same message.

## Building

Requires rust with target wasm32-wasip2 installed and the `wash` tool for fetching the dependencies and building the component.

run:

```sh
just build
```
