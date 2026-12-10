# Installation

This chapter lists what you need, how to add the SDK to a crate, and which
Cargo features choose the oldest Redis version the module supports.

## Requirements

- Rust 1.88 or later. The SDK repository pins Rust 1.100.1 in its
  `rust-toolchain.toml` for its own builds.
- A C compiler. The SDK's build script compiles a small C stub with the `cc`
  crate.
- A 64-bit target for the default build, which uses bindings committed to the
  repository. The `bindgen-runtime` and `bindgen-static` features generate
  the bindings instead, for any target, and need libclang.
- Redis 6.0 or later to load the module. Which version you need depends on
  the compatibility floor you choose and the features you use.

## Add the dependency

3.0 is not published to crates.io. Depend on it from git, pinned to a
pre-release tag. A module is a dynamic library, so its crate type is
`cdylib`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
redis-module = { git = "https://github.com/joshrotenberg/redismodule-rs", tag = "v3.0.0-alpha.2" }
# Only for the attribute and derive macros: #[command], the server event
# handler, INFO and defrag attributes, and #[derive(RedisValue)] and
# #[derive(InfoSection)].
redis-module-macros = { git = "https://github.com/joshrotenberg/redismodule-rs", tag = "v3.0.0-alpha.2" }
```

The tag is a pre-release; the crates inside it are version `3.0.0`. Keep
both entries on the same tag or revision. To build against a later commit,
use `rev = "<commit>"` in both lines instead of `tag`.

This guide follows the repository's `master` branch. Some APIs it describes,
such as authentication callbacks, are newer than the latest pre-release tag.
To use them, depend on `branch = "master"` in both entries and commit your
module's `Cargo.lock`, which pins the exact revision until you run
`cargo update -p redis-module`.

The SDK declares `links = "redismodule"`, so Cargo refuses to link two copies
of it into one module. The upstream 2.x crates have no `links` key, so Cargo
cannot catch an accidental mix of 2.x and 3.0; check `cargo tree -d` if you
are migrating.

To work on a module and a local SDK checkout together, the
[README](https://github.com/joshrotenberg/redismodule-rs#using-it) shows the
`[patch]` section that points both crates at the checkout.

## Choose a compatibility floor

The floor is the oldest Redis version the module supports. Select exactly
one of these features:

| Feature | Floor |
|---|---|
| `min-redis-compatibility-version-6-0` | Redis 6.0 (the default) |
| `min-redis-compatibility-version-6-2` | Redis 6.2 |
| `min-redis-compatibility-version-7-0` | Redis 7.0 |
| `min-redis-compatibility-version-7-2` | Redis 7.2 |
| `min-redis-compatibility-version-7-4` | Redis 7.4 |
| `min-redis-compatibility-version-8-0` | Redis 8.0 |

To pick a floor other than the default, turn off the default features:

```toml
[dependencies]
redis-module = { git = "https://github.com/joshrotenberg/redismodule-rs", tag = "v3.0.0-alpha.2", default-features = false, features = ["min-redis-compatibility-version-7-2"] }
```

The floor is a compile-time assumption about the module API. It does not
probe the running server, and it does not add APIs to an older one. A higher
floor can change a return type. For example,
`EventContext::add_post_notification_job` returns `APIResult<Status>` at the
6.0 floor, because the native function arrived in Redis 7.2 and may be
missing, and plain `Status` at the 7.2 floor. Check for an optional API at
runtime with `ctx.api_available("AddPostNotificationJob")`.

Load and test the module on the oldest server you claim to support. Some
features have their own requirements regardless of the floor: module
configurations need Redis 7.0, subcommands and command info need 7.0, and
authentication callbacks need 7.2 at runtime.

For several modules in one workspace with different floors, see
[Redis API floors in module workspaces](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/COMPATIBILITY-FLOORS.md).

## Other features

| Feature | Effect |
|---|---|
| `bindgen-runtime`, `bindgen-static` | Generate the bindings with bindgen instead of using the committed ones. Both need libclang. |
| `system-allocator-fallback` | Lets the Redis allocator fall back to the system allocator outside a Redis server, so `cargo test` can run. Enable it in `[dev-dependencies]` only. See [Testing](testing.md). |
