# Configuration

A module can register settings that Redis manages like its own: they
appear in `CONFIG GET` and `CONFIG SET`, and can be set at startup or with
`MODULE LOADEX ... CONFIG`. Module
configurations need Redis 7.0. On an older server, registering one fails
and the module does not load.

## Storage

Each setting is backed by a `static` that Redis reads and writes through
the SDK. Choose storage that fits the value:

| Storage | Use |
|---|---|
| `AtomicI64`, `AtomicBool` | Numbers and booleans. |
| `RedisGILGuard<T>` | Values read while Redis's lock is held: numbers, booleans, `String`, `Vec<u8>` and enums. |
| `Mutex<T>` | The same values, for code that reads them without Redis's lock. |
| `ParsedStringConfig<T>` | Text validated and parsed into `T` when it is set. |
| A custom `ConfigurationValue<T>` | Anything else. |

Use `String` storage for UTF-8 text and `Vec<u8>` for arbitrary bytes.
`enum_configuration!` declares an enum that can back an enum setting. From
[examples/configuration.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/configuration.rs):

```rust,ignore
{{#include ../../examples/configuration.rs:storage}}
```

The value a static starts with is only a seed. The default in the
registration entry is what Redis uses.

## Registration

List settings in the `configurations` field of `redis_module!`, grouped by
type:

```rust,ignore
{{#include ../../examples/configuration.rs:configurations}}
```

A numeric entry is `[name, storage, default, min, max, flags, on_changed]`.
String, boolean and enum entries leave out `min` and `max`. Redis names a
setting `<module>.<name>`, so the first entry above is
`configuration.i64`.

`ConfigurationFlags` include `DEFAULT`, `IMMUTABLE` (set only at load time)
and `MEMORY` (a numeric setting that accepts units such as `8mb`).

The other fields are optional:

- `module_args_as_configuration: true` lets module arguments, given as
  `name value` pairs with the unprefixed name, replace the registered
  defaults. An explicit `CONFIG` value at load time still wins.
- `module_config_get` and `module_config_set` register two admin commands
  that run `CONFIG GET` and `CONFIG SET` for the module's settings, adding
  the module prefix.

The macro registers and loads the settings before it calls `init`, so
`init` sees the loaded values:

```rust,ignore
{{#include ../../examples/configuration.rs:init}}
```

A registration or load error rejects the module before `init` runs.

## Validation and change callbacks

Redis checks types, numeric bounds and `IMMUTABLE`. For anything else,
validate in a `ParsedStringConfig` parser or a custom `ConfigurationValue`.
A rejected value leaves the previous one in place. From
[examples/parsed_configuration.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/parsed_configuration.rs):

```rust,ignore
{{#include ../../examples/parsed_configuration.rs:parser}}
```

```rust,ignore
{{#include ../../examples/parsed_configuration.rs:register}}
```

`on_changed` runs after a new value is stored. It receives a
`ConfigurationContext`, the setting's name and the storage. It cannot
reject the change. Redis can call setters again to roll back a
`CONFIG SET` that changes several settings and fails partway, so an
observer may see a value that does not last. Do not tie irreversible work
to it.

## Reading values

Read atomics directly. Lock a `RedisGILGuard` with any context that proves
the Redis lock is held, as the `init` above does. Read a
`ParsedStringConfig` with `with_value`, which hands a closure the text and
the parsed value together:

```rust,ignore
{{#include ../../examples/parsed_configuration.rs:read}}
```

[Module configurations](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/CONFIGURATION.md)
covers manual registration from `init`, load precedence, the module argument
syntax, and keeping settings across a reload.
