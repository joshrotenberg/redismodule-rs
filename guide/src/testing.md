# Testing

Test a module at two levels: plain Rust tests for the logic that does not
need Redis, and integration tests against a real `redis-server` for
everything that touches the module API.

## Unit tests and the allocator

`redis_module!` installs the Redis allocator as the crate's global
allocator. Outside a Redis server there is no Redis allocator, so a unit
test that allocates aborts. Enable `system-allocator-fallback` for tests
only, from the same source as the main dependency so Cargo builds one copy:

```toml
[dev-dependencies]
redis-module = { git = "https://github.com/joshrotenberg/redismodule-rs", tag = "v3.0.0-alpha.2", features = ["system-allocator-fallback"] }
```

Never enable it in a production build.

## Test a parser without Redis

Keep byte parsing in ordinary functions that take `&[u8]` and return Rust
values. A command calls them on `ArgCursor::next_bytes()`, and unit tests
and fuzzers call them directly. From
[examples/module-testing](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/module-testing/src/lib.rs):

```rust,ignore
{{#include ../../examples/module-testing/src/lib.rs}}
```

[examples/handler-testing](https://github.com/joshrotenberg/redismodule-rs/tree/master/examples/handler-testing)
goes further: the handler's body talks to Redis through a small trait, so a
scripted fake can test it without a server, while the registered command
passes a real implementation.
[Testing module inputs and pure parsers](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/TESTING-MODULES.md)
explains both examples and a fuzzing setup.

These tests cover logic only. Registration, replies, keys and lifecycle
need a server.

## Integration tests

An integration test builds the module, starts `redis-server` with
`--loadmodule`, and talks to it with a Redis client. The repository's own
suite does this through `TestConnection` in
[tests/utils.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/tests/utils.rs),
which picks a free port, starts the server with the example module, waits
for it and shuts it down when dropped. A test then reads like this, from
[tests/integration.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/tests/integration.rs):

```rust,ignore
{{#include ../../tests/integration.rs:hello}}
```

A module crate can follow the same pattern with a few lines of its own. A
minimal version, using the `redis` crate:

```rust,ignore
use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(module: &str, port: u16) -> (Server, redis::Connection) {
    let child = Command::new("redis-server")
        .args(["--port", &port.to_string(), "--save", "", "--loadmodule", module])
        .spawn()
        .expect("redis-server starts");
    let server = Server(child);
    let client = redis::Client::open(format!("redis://127.0.0.1:{port}/")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(con) = client.get_connection() {
            return (server, con);
        }
        assert!(Instant::now() < deadline, "redis-server did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
}
```

The module path is the library Cargo built, such as
`target/debug/libmy_module.so` (`.dylib` on macOS). Make sure it is built
and current before the tests run, for example by running `cargo build`
first in scripts and CI.

Test on the oldest Redis version the module supports as well as the newest.
Several behaviors in this guide differ between versions.

## Running the repository's suite

To run the SDK's own tests:

```sh
cargo build --examples
cargo test --test integration
```

`cargo test --test integration` does not rebuild the examples, so build
them first after any change. `TEST_REDIS_SERVER_BIN` selects the
`redis-server` binary, which makes it easy to run the suite against several
Redis versions.
