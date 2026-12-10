# Migrating from 2.x

3.0 closes ways that safe code could reach undefined behavior, returns
results that 2.x dropped, and reports errors the way Redis does. Most
modules meet only a few of the changes. The
[3.0 migration guide](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/MIGRATING-3.0.md)
has the complete list. This chapter covers the common ones.

## Setup

- Use Rust 1.87 or later.
- Depend on `redis-module`, and on `redis-module-macros` for the attribute
  and derive macros, from the same `git` source and `tag` or `rev`; see
  [Installation](installation.md). Do not list
  `redis-module-macros-internals` or `redis-module-common`.
- Remove a `linkme` dependency unless the module uses `linkme` itself. The
  registration attributes use the SDK's own copy.
- libclang is no longer needed: the bindings are pregenerated for 64-bit
  targets, and `bindgen-runtime` is no longer a default feature.

## Changes the compiler reports

**Context views.** `init`, `deinit`, event handlers, jobs and shared
helpers take a context view instead of `&Context`: `init` takes
`&RegistrationContext`, `deinit` and event callbacks `&EventContext`, and
helpers that only call Redis can take `&RuntimeContext`. See
[Module lifecycle](lifecycle.md#context-views).

**Replication returns a status.** `replicate` and `replicate_verbatim`
return `Status` and are `#[must_use]`. Check for `Status::Err`; see
[Replication](replication.md).

**Native types implement `NativeType`.** Replace hand-written
`extern "C"` callbacks with the `NativeType` trait, its optional traits and
a `static RedisType`; see [Native types](native-types.md).

**Key data borrows are scoped.** Borrowed key data is lent to a closure
through `with_value`, `with_value_mut` and `with_string_dma`; see
[Scoped borrows](keys.md#scoped-borrows).

**Timers use typed handles.** `create_timer` returns a
`Result<TimerHandle<T>, RedisError>`, and `cancel_timer` and
`timer_remaining` take the handle. Timers cannot be created in `init`; see
[Timers](timers.md).

**Blocking returns a result.** `block_client` returns
`Result<BlockedClient, RedisError>`; see
[Threads and blocking](threads.md).

**Argument parsing.** `NextArg::next_str` is removed. Use `ArgCursor`, or
`next_arg` followed by `try_as_str`:

```rust,ignore
// 2.x
let mut args = args.into_iter().skip(1);
let key = args.next_arg()?;
let field = args.next_str()?;

// 3.0
let mut args = ArgCursor::new(&args[1..]);
let key = args.next_arg()?; // &RedisString
let field = args.next_str()?; // &str, borrowed from args
args.done()?;
```

`RedisString` lookups in collections use bytes:
`set.contains("NX".as_bytes())` instead of `set.contains("NX")`.

**Key method results.** `delete` and `unlink` return
`Result<bool, RedisError>`. `hash_set` and `hash_del` return
`Result<usize, RedisError>`.

**Errors.** `RedisError` no longer converts from every error type. The
common standard library errors still convert; for others use
`.map_err(RedisError::from_error)?`.

**Raw items** moved under `redis_module::raw`, and functions that take raw
pointers are now `unsafe` or private.

**New reply variants.** `RedisValue` gained `InsertionOrderedMap`,
`Error(String)` and `NullArray`, and `RedisValueKey` gained
`SimpleString`. Exhaustive matches need new arms.

## Changes that compile unchanged

- Errors the SDK generates now start with `ERR` or another Redis error
  code. Update tests that compare exact messages.
- An error inside a call reply converts to `RedisValue::Error`, where 2.x
  gave a `StringBuffer`.
- `read_string` returns an error for RDB text that is not valid UTF-8. Use
  `read_string_buffer` for arbitrary bytes.
- Replication is refused during a write pause.
- `try_lock` returns `None` when the server lacks the nonblocking lock
  API, as on older Redis 6.0 releases.
- A module's unit tests need `system-allocator-fallback`; see
  [Testing](testing.md#unit-tests-and-the-allocator).

[A porting example](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/PORTING-EXAMPLE.md)
shows one real module's port side by side.
