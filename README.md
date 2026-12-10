# redis-module

A Rust SDK for writing [Redis modules](https://redis.io/docs/latest/develop/reference/modules/):
safe wrappers over the Redis module API, the `redis_module!` macro that
registers a module's commands, data types and event handlers, and the raw
bindings for everything else.

This is version 3.0.0, a fork of
[RedisLabsModules/redismodule-rs](https://github.com/RedisLabsModules/redismodule-rs).
It fixes soundness and correctness bugs in 2.x, wraps more of the module API,
and makes the breaking changes those fixes needed. 3.0.0 is a pre-release and
is not published to crates.io. [CHANGES-FROM-UPSTREAM.md](CHANGES-FROM-UPSTREAM.md)
lists every change and the upstream issues and pull requests it relates to.

**Guide:** the [SDK guide](guide/src/SUMMARY.md) walks through writing a
module, from a first command to shipping it. Build it locally with
`mdbook serve guide`.

## What 3.0 changes

A module still declares itself with `redis_module!` and works through
`Context`, as with 2.x. What changes is what safe code can get wrong:

- **Open keys survive the SDK's keyspace changes.** A call that deletes or
  rewrites a key, a pop that empties a list, or a yield used to leave an open
  key pointing at freed memory. The SDK closes the keys a change made through
  it affects before the change happens, and re-opens them on their next use.
- **Key data borrows are scoped.** A string value, a string DMA view or a
  native type value is lent to a closure, and while it runs the SDK refuses
  calls, other key operations and yields on that thread. Native types are
  declared as `RedisType<T>`, so a value is read back as the type it was
  stored as.
- **One reply per blocked client.** A blocked-client handle dropped without a
  reply sends an error, so its client is not left waiting. A key-blocking
  callback that returns no reply sends an error instead, and a reply it
  streams through `key_blocking_reply` is counted: an incomplete reply is
  finished and a second one refused, which keeps the client in sync.
- **Panics stay in the module.** Commands, callbacks and native type methods
  that the SDK registers run inside panic guards, so a panic becomes an error
  reply or a log line instead of unwinding into Redis.
- **Compatibility floors.** A module chooses the oldest Redis it supports, from
  6.0 up, at compile time. An API added after that floor returns an error when
  the running server lacks it.
- **Command metadata.** `CommandBuilder` registers subcommands, key specs and
  ACL categories, and fills in what `COMMAND DOCS` reports. It checks all of it
  before registering anything.

[CHANGES-FROM-UPSTREAM.md](CHANGES-FROM-UPSTREAM.md) has the details of each,
and [docs/MIGRATING-3.0.md](docs/MIGRATING-3.0.md) what a 2.x module changes.

## Using it

3.0.0 is not published to crates.io. Depend on it from git, pinned to a
pre-release tag:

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

The tag is a pre-release; the crates inside it are version `3.0.0`. To build
against a later commit, use `rev = "<commit>"` instead of `tag`, the same in
both lines.

For a module developed alongside this fork, use `branch = "master"` in both
dependency entries and commit the module's `Cargo.lock`. The lockfile pins the
actual revision until `cargo update -p redis-module` resolves the SDK packages
again; review that lockfile diff before deploying it. APIs described on master
may be newer than the current pre-release tag.

To test an SDK checkout before pushing it, put these overrides in the
**consuming workspace's root** manifest, keeping the Git dependency entries:

```toml
[patch."https://github.com/joshrotenberg/redismodule-rs"]
redis-module = { path = "../redismodule-rs" }
redis-module-macros = { path = "../redismodule-rs/redismodule-rs-macros" }
redis-module-macros-internals = { path = "../redismodule-rs/redismodule-rs-macros-internals" }
```

Use paths to your checkout, update the lockfile, and inspect `cargo tree` to
confirm the intended local packages were selected. Remove the overrides and
update the lockfile again when returning to the Git source.

The SDK declares `links = "redismodule"`, so Cargo rejects two packages that
declare that same native library identity. Legacy SDKs without a `links` key
are not protected by that check: inspect `cargo tree -d` and avoid linking an
upstream 2.x SDK alongside this fork's API globals in one module.

A module that used 2.x: [docs/MIGRATING-3.0.md](docs/MIGRATING-3.0.md) lists
what to change. [CHANGELOG.md](CHANGELOG.md) lists what changed in each version.

## Requirements

- Rust 1.88 or later. The repository pins 1.100.1 in `rust-toolchain.toml`.
- A C compiler: the build compiles a small C stub with `cc`.
- A 64-bit target for the default build, which uses the bindings committed in
  `src/redisraw/bindings.rs`. The `bindgen-runtime` and `bindgen-static`
  features generate them instead, for any target, and need libclang.
- Redis 6.0 or later, depending on the feature floor below. CI builds every
  floor and runs the tests against pinned Redis 7.2, 7.4 and 8.0 through
  8.10 releases.

## A first module

From a clone of this repository:

```bash
cargo build --example hello
redis-server --loadmodule ./target/debug/examples/libhello.dylib   # libhello.so on Linux
redis-cli hello.mul 31 11
```

`hello.mul` replies with its arguments and their product. Its source,
[examples/hello.rs](examples/hello.rs):

```rust
use redis_module::{Context, RedisError, RedisResult, RedisString, redis_module};

fn hello_mul(_: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() < 2 {
        return Err(RedisError::WrongArity);
    }

    let nums = args
        .into_iter()
        .skip(1)
        .map(|s| s.parse_integer())
        .collect::<Result<Vec<i64>, RedisError>>()?;

    let product = nums.iter().product();

    let mut response = nums;
    response.push(product);

    Ok(response.into())
}

redis_module! {
    name: "hello",
    version: redis_module::module_version!(),
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [],
    commands: [
        ["hello.mul", hello_mul, "", 0, 0, 0, ""],
    ],
}
```

The [examples](examples) directory has a module for most of the API: keys,
hashes, lists, streams, native data types, calls, blocked clients, threads,
timers, server and keyspace events, configuration, ACL checks, the event loop,
and INFO sections. The API follows the module API's concepts, so the
[module API reference](https://redis.io/docs/latest/develop/reference/modules/modules-api-ref/)
applies to it.

## Documentation

- [Feature reference](docs/FEATURES.md): command builders, module version and
  initialization, keyspace subscriptions, feature flags, bindings,
  configurations, blocking clients, module users, timers, the server clock,
  cluster key names and upgrades.
- [Migrating from 2.x](docs/MIGRATING-3.0.md) and a
  [real port from 2.x](docs/PORTING-EXAMPLE.md).
- [Compatibility floors](docs/COMPATIBILITY-FLOORS.md): choosing the oldest
  Redis a module supports.
- [Command replies](docs/COMMAND-REPLIES.md) and
  [native data types](docs/NATIVE-TYPES.md), including RDB loading errors.
- [Configuration](docs/CONFIGURATION.md) and
  [authentication](docs/AUTHENTICATION.md).
- [Keyspace notifications](docs/KEYSPACE-NOTIFICATIONS.md): writing from a
  notification, with the [notification-to-stream example](examples/keyspace_to_stream.rs).
- [INFO handlers](docs/INFO-HANDLERS.md) and [cluster mode](docs/CLUSTER.md).
- [Testing module inputs and parsers](docs/TESTING-MODULES.md) without Redis.
- [Upgrading a loaded module](docs/UPGRADING-MODULES.md) and
  [shipping a native module](docs/SHIPPING-MODULES.md).
- [Module API coverage](docs/API-COVERAGE.md): which module API functions have
  safe wrappers, and the Redis version that added each.
- API documentation: `cargo doc --open`. The pages on docs.rs are for the
  upstream 2.x crate. Read these guides from the same tag or commit as your
  dependency.

## Building and testing

```bash
cargo build --examples
cargo test
```

The integration tests start `redis-server` processes on loopback ports in
isolated directories, so `redis-server` needs to be on the `PATH`, or named by
`TEST_REDIS_SERVER_BIN`. To test another floor:

```bash
cargo test --no-default-features --features min-redis-compatibility-version-7-2
```

`cargo test --test integration` alone does not rebuild the example modules it
loads; run `cargo build --examples` first, or plain `cargo test`.
[CONTRIBUTING.md](CONTRIBUTING.md#validation) has the full validation steps and
how to build the pinned Redis servers that CI tests against.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) covers
branches, the review workflow and validation. The upstream README is kept as
[README.upstream.md](README.upstream.md).

## License

BSD-3-Clause, as upstream. See [LICENSE](LICENSE).
