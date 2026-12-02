# Authenticate User

Authenticate user component that works similarly to the native function `authenticateUser`. It
generates a JWT for a user through the `generateJwt` mutation of the data-api.

The step gets the data-api resource as its first argument, as the CRUD steps do.

## Differences from the JavaScript version

- The output is the whole `generateJwt` object, the same as v1, even though the output option is
  typed Text.
- On GraphQL errors, the error message is the messages of the errors joined together. v1 threw
  the whole errors array.
- When `data` is null, the step fails with a clear error. v1 failed with a JavaScript
  `TypeError`.
- Credentials that are not set are left out of the GraphQL variables, as `JSON.stringify` does in
  v1.
- The authentication profile option is a record that this component defines
  (`authentication-profile-option`): the profile `id`, its `kind`, and `username`/`password` or
  `user-id`. The shared types only have `betty-authentication-profile` with an `id`. The compiler
  and the runtime must build this record (see the TODO in `wit/world.wit`).
- `user-id` is an `s64`, while GraphQL `Int` is 32-bit, so a negative placeholder id from the
  capture can pass through.
- There is no Elixir Wasmex test: Wasmex 0.12 cannot load a component that imports a resource
  (the same as `create` and `update`). The logic is unit-tested with a mock of the data-api.

## Building

Requires rust with target wasm32-wasip2 installed and the `wash` tool for fetching the dependencies and building the component.

run:

```sh
just build
```
