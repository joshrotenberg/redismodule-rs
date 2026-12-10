# Threads and blocking

Redis runs module callbacks on its main thread, one at a time. A command
that takes a long time stalls every client. The SDK offers three ways
around that: a worker thread that locks Redis when it needs it, a blocked
client that a worker replies to later, and a client blocked on keys until
they are ready.

## Worker threads

`ThreadSafeContext::new()` creates a context that is not tied to any
client. A worker thread calls `lock()` to take Redis's global lock and gets
a `ContextGuard`, which derefs to a runtime context: it can call commands,
open keys, log and replicate. Dropping the guard releases the lock. From
[examples/threads.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/threads.rs):

```rust,ignore
{{#include ../../examples/threads.rs:worker}}
```

While a worker holds the lock, the main thread waits for it. Hold it only
while touching Redis, and do slow work with the lock released. `try_lock()`
returns `None` instead of waiting.

`MODULE_CONTEXT` is a static detached context with logging methods and
`lock()`, usable from any thread once the module has loaded.

## Blocking a client

`ctx.block_client()` blocks the calling client and returns a
`BlockedClient`. Move it to a worker, wrap it with
`ThreadSafeContext::with_blocked_client`, and call `reply` when done. The
command returns `RedisValue::NoReply`, because the reply comes later. From
[examples/block.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/block.rs):

```rust,ignore
{{#include ../../examples/block.rs:block}}
```

`reply` does not need the lock. It returns `Status`, and a second reply
returns `Status::Err`. Dropping the context without replying unblocks the
client with an error reply.

`block_client` returns an error without blocking when the context cannot
block: inside `MULTI`, in a script, in a module call without blocking
permission, or when the client is already blocked.

## Replying on the main thread

`block_client_on_reply` blocks the client until a worker hands over a value.
Redis then calls `on_reply` on the main thread with the value, or
`on_timeout` if the timeout passes first, and replies with what the
callback returns. The callbacks get a full `Context`, so they can call
commands and open keys. It needs Redis 7.2.

```rust,ignore
{{#include ../../examples/block.rs:callbacks}}
```

```rust,ignore
{{#include ../../examples/block.rs:on_reply}}
```

The first argument is an `Option<Duration>` timeout. Once the client is
blocked, the command must return `NoReply`. An error returned after
blocking, for example with `?`, would be a second reply, so report errors
through `on_reply`.

## Blocking on keys

`block_client_on_keys` blocks the client until one of the given keys is
signaled ready, as `BLPOP` does. It takes the keys, a `KeyBlockingTimeout`
(`KeyBlockingTimeout::INFINITE`, or a value converted from milliseconds
with `try_from`), whether a deleted key should wake the client (Redis 7.2
and later), data owned by the waiter, and two callbacks. From
[examples/key_blocking.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/key_blocking.rs):

```rust,ignore
{{#include ../../examples/key_blocking.rs:block_on_keys}}
```

The result is a `KeyBlockingResult`:

- `Blocked { unblock_on_delete }`: Redis owns the waiter. Return `NoReply`.
- `Denied(data)`: the client cannot block, because it is in a script, a
  transaction or a module call. The data comes back, and the command should
  reply as if it did not block, as `BLPOP` does inside `MULTI`.

When a key is signaled, `on_ready` runs with the waiter's data.
`ctx.blocked_client_ready_key()` names the key. Return `Ok(Some(value))` to
reply, or `Ok(None)` to keep waiting. Always recheck the key, because
another client may have taken the data first:

```rust,ignore
{{#include ../../examples/key_blocking.rs:ready}}
```

Redis signals keys that its own commands change. A module that changes a
key through the key API signals it with `ctx.signal_key_as_ready`:

```rust,ignore
{{#include ../../examples/key_blocking.rs:signal}}
```

For replies built piece by piece inside these callbacks, see
`ctx.key_blocking_reply()` in the API docs and
[Command replies](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/COMMAND-REPLIES.md).

## Module state behind the lock

Global state that is only touched while Redis's lock is held can live in a
`RedisGILGuard<T>`. `lock` takes anything that proves the lock is held,
such as a `Context` or a worker's `ContextGuard`:

```rust,ignore
{{#include ../../examples/threads.rs:gil_data}}
```

```rust,ignore
{{#include ../../examples/threads.rs:gil}}
```

The example declares the guard with `lazy_static`. `RedisGILGuard::new` is a
`const fn`, so a plain `static` works when the value can be built in a
constant. Use `Mutex` or atomics instead for state that threads touch
without the Redis lock.

## Blocking calls

To run a command that itself blocks, such as `BLPOP`, from module code, use
`call_blocking`, described in [Calling commands](calling.md#blocking-calls).
