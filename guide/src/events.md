# Server events and keyspace notifications

Redis tells modules about two kinds of change: keyspace notifications when
keys change, and server events when the server itself changes, such as a
flush, a role change or a shutdown.

## Keyspace notifications

A keyspace notification fires when a key changes. A module subscribes in
`redis_module!` with `event_handlers`, giving one or more `NotifyEvent`
classes and a handler. From
[examples/events.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/events.rs):

```rust,ignore
{{#include ../../examples/events.rs:handlers}}
```

Combine classes in one entry as `[@STRING @HASH: handler]`. The classes are
`GENERIC`, `STRING`, `LIST`, `SET`, `HASH`, `ZSET`, `EXPIRED`, `EVICTED`,
`STREAM`, `MODULE`, `NEW`, `LOADED`, `MISSED`, `TRIMMED`, `KEYSPACE`,
`KEYEVENT` and `ALL`. A class the running server does not support is logged
and dropped.

A handler takes `(&EventContext, NotifyEvent, &str, &[u8])`: the context,
the event's class, the event name (such as `set`) and the key. Module
subscribers receive notifications whatever the server's
`notify-keyspace-events` setting is; that setting only controls Pub/Sub
delivery.

`event_handlers` are registered last during loading, after `init`
succeeds. To subscribe later, call `ctx.subscribe_to_keyspace_events` with
a mask and a handler wrapped in `redis_event_handler!`. From
[examples/runtime_events.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/runtime_events.rs):

```rust,ignore
{{#include ../../examples/runtime_events.rs:subscribe}}
```

Each call adds a subscription. Subscriptions last until the module
unloads. Locked workers cannot subscribe.

## Writing from a notification

A notification runs while Redis is in the middle of changing a key. Do not
write from the handler itself. Copy what you need and queue a
post-notification job with `ctx.add_post_notification_job`. Redis runs the
job once it is safe to write, before the command that triggered the
notification finishes, as part of the same unit of work:

```rust,ignore
{{#include ../../examples/events.rs:on_event}}
```

Post-notification jobs need Redis 7.2. At the 7.2 floor and above,
`add_post_notification_job` returns `Status`; below it returns
`APIResult<Status>`, because the function may be missing. Check
`ctx.api_available("AddPostNotificationJob")` in `init` if the module
depends on it.

[examples/keyspace_to_stream.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/keyspace_to_stream.rs)
is a complete design: it copies the database, event and key, skips work on
replicas and during loading, and appends to a stream from the job with a
replicated `XADD`.

```rust,ignore
{{#include ../../examples/keyspace_to_stream.rs:on_event}}
```

```rust,ignore
{{#include ../../examples/keyspace_to_stream.rs:append}}
```

A job owns its data. Never keep the event context, an open key, or a
reference into the handler's arguments. While Redis pauses writes, every
call from a job fails with this error:

```text
ERR post-notification jobs cannot call commands while Redis pauses replication
```

[Writing from keyspace notifications](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/KEYSPACE-NOTIFICATIONS.md)
explains these cases and how to shut such a module down cleanly.

## Sending notifications

A module command that changes keys through the key API should raise its
own notifications. `ctx.notify_keyspace_event(class, event, &key)` returns
`Status`, and `notify_keyspace_event_bytes` takes a binary event name and
returns a `Result`:

```rust,ignore
{{#include ../../examples/events.rs:send}}
```

Subscribers run synchronously during the call.

## Server events

Server events report changes to the server itself. Mark a function with an
attribute and the SDK subscribes it during loading. The event types are in
`redis_module::server_events`.

| Attribute | Handler arguments after `&EventContext` |
|---|---|
| `#[role_changed_event_handler]` | `ServerRole` |
| `#[loading_event_handler]` | `LoadingSubevent` |
| `#[flush_event_handler]` | `FlushSubevent` |
| `#[flush_info_event_handler]` | `FlushSubevent, FlushInfo` |
| `#[swapdb_event_handler]` | `SwapDbInfo` |
| `#[module_changed_event_handler]` | `ModuleChangeSubevent` |
| `#[config_changed_event_handler]` | `&[&str]`, the changed names |
| `#[cron_event_handler]` | `u64`, the server's `hz` |
| `#[shutdown_event_handler]` | none |

From
[examples/server_events.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/server_events.rs):

```rust,ignore
{{#include ../../examples/server_events.rs:handlers}}
```

To subscribe at runtime, call `ctx.subscribe_to_server_event` with a
`ServerEventHandler` variant, such as `ServerEventHandler::Cron(handler)`.
The variants are `RuleChanged` (role changes), `Loading`, `Flush`,
`FlushInfo`, `SwapDb`, `ModuleChange`, `ConfigChanged`, `Cron` and
`Shutdown`. Attribute handlers run first, then runtime handlers in the
order they were added. An event the running server does not support
returns an error.

Follow Redis's rules for each event. For example, do not modify keys from
a flush callback.
