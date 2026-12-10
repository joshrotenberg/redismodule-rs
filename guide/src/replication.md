# Replication

Replicas and the AOF see only what a module replicates. Redis does not
inspect what a module command did, so a write that is not replicated
exists on the primary only and is lost on restart if the AOF is the
persistence source.

## What replicates by itself

Nothing a module does replicates by itself:

- Writes through the key API, such as `with_string_dma`, `hash_set`,
  `list_push_head`, `set_value` and `set_expire`, are not propagated.
- `ctx.call` does not replicate the command it runs.

Choose one of the three ways below for every command that writes.

## Three ways to replicate

From
[examples/replicate.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/replicate.rs):

```rust,ignore
{{#include ../../examples/replicate.rs:write}}
```

| Method | Replicates | Use when |
|---|---|---|
| `ctx.replicate_verbatim()` | The module command as the client sent it | Running the command again on a replica gives the same result. |
| `ctx.replicate(command, args)` | Any command you name | The effect is better described by another command, or the command is not deterministic. |
| `CallOptionsBuilder::new().replicate()` | The command run by `call_ext` | The write is itself a `call_ext`. |

`replicate_verbatim` is available on `Context`, in a command handler. The
replica must have the same module loaded to run the command.

`replicate` and `replicate_verbatim` return `Status`, and both are
`#[must_use]`. Treat `Status::Err` as a failure: the change did not reach
replicas or the AOF. The lists example turns it into an error reply:

```rust,ignore
{{#include ../../examples/lists.rs:replicated}}
```

Some examples in the repository, such as `string.set` and `expire`, write
through the key API without replicating, to keep them short. Do not copy
that into a module that runs with replicas or an AOF.

## Replicating outside a command

`ctx.replicate` works from timers, server events and locked workers too:

```rust,ignore
{{#include ../../examples/replicate.rs:timer}}
```

```rust,ignore
{{#include ../../examples/replicate.rs:worker}}
```

## Replication pauses

`CLIENT PAUSE` in `WRITE` or `ALL` mode, `FAILOVER` and a manual
`CLUSTER FAILOVER` pause writes. Redis can abort if a module replicates
during the pause, so the SDK refuses: `replicate` and `replicate_verbatim`
return `Status::Err`, and `call_ext` with a replicate option returns an
error without running the command.

Flag commands that replicate `write` or `may-replicate`. Redis postpones
such commands during a write pause. Background work in timers, server
events, post-notification jobs and workers keeps running, so check
`ctx.avoid_replication_traffic()` before changing data you would replicate
from there. It returns `true` while writes are paused.

## Primaries and replicas

`ctx.get_flags()` returns `ContextFlags` describing the server and the
current context, including `MASTER`, `SLAVE`, `LOADING`, `READONLY` and
`CLUSTER`. From
[examples/ctx_flags.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/ctx_flags.rs):

```rust,ignore
{{#include ../../examples/ctx_flags.rs:role}}
```

Background work that writes should run only on a writable primary. From
[examples/keyspace_to_stream.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/keyspace_to_stream.rs):

```rust,ignore
{{#include ../../examples/keyspace_to_stream.rs:gate}}
```

A replica receives the primary's replicated writes, so a module that writes
on its own on a replica makes the two diverge.
