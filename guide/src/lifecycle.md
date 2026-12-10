# Module lifecycle and contexts

This chapter covers what happens when Redis loads and unloads a module, and
the context types that each callback receives.

## The `redis_module!` declaration

`redis_module!` takes its fields in a fixed order. The first four are
required; the rest are optional:

```rust,ignore
redis_module! {
    name: "mymodule",                      // a constant &str without NUL bytes
    version: 1,                            // or redis_module::module_version!()
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [MY_TYPE],                 // native types, possibly empty
    acl_categories: ["mymodule",],         // custom ACL categories
    init: init,                            // may repeat
    deinit: deinit,                        // may repeat
    info: info_handler,                    // INFO callback
    auth: authenticate,                    // authentication callback
    commands: [ /* tuples and builders */ ],
    event_handlers: [[@STRING @HASH: on_event]],
    configurations: [ /* i64, string, bool and enum groups */ ],
}
```

`name` can be a string literal, a named constant, `concat!` or `env!`. The
macro builds its C string at compile time and supports names longer than 63
bytes. The other fields are covered in their own chapters.

## What happens at load

When Redis loads the library, the generated `RedisModule_OnLoad`:

1. initializes the module API and Redis's allocator;
2. creates the native data types listed in `data_types`;
3. registers the custom ACL categories;
4. registers the commands in `commands`, then commands declared with the
   `#[command]` attribute;
5. registers defrag callbacks;
6. registers and loads the module configurations, so their values are in
   place before `init` runs;
7. registers the INFO callback and the server event handlers declared with
   attributes;
8. calls each `init` function in order;
9. registers the `auth` callback;
10. subscribes the `event_handlers` to keyspace events.

If any step or any `init` fails, the load fails and the SDK removes what the
load registered. Keyspace subscriptions come last because Redis before 7.2.4
keeps them after a failed load.

`init` receives the module arguments, the words after the library path in
`--loadmodule` or `MODULE LOAD`:

```rust,ignore
fn init(ctx: &RegistrationContext<'_>, args: &[RedisString]) -> Status
```

A hook that does not register anything can take `&RuntimeContext` instead.
Return `Status::Err` to refuse the load; log the reason with
`ctx.log_warning` first, because Redis reports only that the load failed.

`deinit` runs on `MODULE UNLOAD`:

```rust,ignore
fn deinit(ctx: &EventContext) -> Status
```

Returning `Status::Err` refuses the unload. Stop worker threads you started
before returning `Status::Ok`; see
[Shipping and upgrading](shipping.md#upgrading-a-loaded-module).

## Registering in `init`

`RegistrationContext` is the only context that can register commands,
native types and configurations, or set module options. `redis_module!`
passes one to `init`. Runtime code cannot obtain one through safe code.
[examples/registration.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/registration.rs)
registers a command from `init`, alongside declared ones, and shows a second
`init` hook that takes the runtime view:

```rust,ignore
{{#include ../../examples/registration.rs}}
```

## Context views

Redis passes a context to every callback. The SDK wraps it in a type that
exposes only what is legal in that callback, so misuse fails to compile
instead of crashing the server. The views form a chain through `Deref`, so a
more specialized view has every method of the views below it:

| View | Received by | Adds |
|---|---|---|
| `RuntimeContext` | shared helpers | calls, keys, database selection, logging, ACL checks, replication |
| `EventContext` | keyspace, server event, timer, post-notification and event loop callbacks; `deinit` | timers, subscriptions, post-notification jobs, blocking calls, yielding |
| `Context` | command handlers | replies, blocking the client, key positions, `replicate_verbatim` |
| `RegistrationContext` | `init` | registering commands, types and configurations; module options |
| `WorkerContext` | a locked `ThreadSafeContext` guard on another thread | calls and keys, but no replies, blocking, subscriptions or yielding |

`Context` dereferences to `EventContext`, which dereferences to
`RuntimeContext`. `RegistrationContext` dereferences to `EventContext`, and
`WorkerContext` to `RuntimeContext`.

Write helpers that several callbacks share against the narrowest view they
need, usually `&RuntimeContext`. Any of the wider views coerces to it:

```rust,ignore
fn check_runtime(ctx: &redis_module::RuntimeContext) -> Result<(), RedisError> {
    ctx.call("PING", &[] as &[&str])?;
    ctx.log_notice("registration runtime helper succeeded");
    Ok(())
}
```

INFO callbacks receive an `InfoContext`, which only builds INFO output, and
authentication callbacks receive an `AuthContext`. Neither is a runtime
context.

## Logging

Every context view has `log_debug`, `log_verbose`, `log_notice` and
`log_warning`, which write to the Redis log at that level. Outside a
callback, the free functions in `redis_module::logging` log without a
context, and `MODULE_CONTEXT.log_notice` and friends log from any thread.

## Panics

The SDK runs commands, callbacks and native type methods inside panic
guards. A panic in a command becomes an error reply; a panic in a callback
becomes a log line. Redis keeps running. This needs the default
`panic = "unwind"` profile setting. A panic before the SDK has initialized
Redis's allocator cannot be caught.

## Statics and reloading

Unloading a module does not reset its Rust statics. On macOS in particular,
a later `MODULE LOAD` can reuse the earlier image and its state. Reset
transient state in `init` on every load.
[examples/lifecycle.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/lifecycle.rs)
does this while keeping the configuration values Redis has already applied:

```rust,ignore
{{#include ../../examples/lifecycle.rs}}
```

The SDK resets its own module-wide state. On unload or a failed load it
frees and clears `MODULE_CONTEXT`, the detached context for background
threads, and the next load stores a fresh one.
