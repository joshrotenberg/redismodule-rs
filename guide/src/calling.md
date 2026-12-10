# Calling commands

A module can run any Redis command from inside a callback. This is how it
reaches data types the key API does not wrap, such as sets and sorted sets,
and how it reuses existing commands.

## `ctx.call`

`ctx.call(command, args)` runs a command and copies the reply into an owned
`RedisValue`. A command error comes back as `Err`. The arguments can be a
slice of `&str`, byte strings, `&String` or `&RedisString`. From
[examples/call.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/call.rs):

```rust,ignore
let res: String = ctx.call("ECHO", &["TEST"])?.try_into()?;
let res: String = ctx.call("ECHO", &[b"TEST"])?.try_into()?;
let res: String = ctx
    .call("ECHO", &[&ctx.create_string("TEST")])?
    .try_into()?;
```

A simple string reply such as `+OK` becomes `RedisValue::SimpleString`. A
bulk string becomes `BulkString` when it is valid UTF-8 and `StringBuffer`
otherwise.

`ctx.call` does not replicate the command it runs. If the command writes,
see [Replication](replication.md).

## `ctx.call_ext` and call options

`call_ext` takes a `CallOptions` and returns a `CallResult`, which is
`Result<CallReply, ErrorReply>`. A `CallReply` borrows the native reply
instead of copying it, and has a variant for each reply type: `I64`,
`String`, `Array`, `Null`, `Map`, `Set`, `Bool`, `Double`, `BigNumber`,
`VerbatimString` and `Unknown`. `RedisValue::from(&result)` converts a
result into an owned value.

Build options with `CallOptionsBuilder`:

| Method | Effect |
|---|---|
| `errors_as_replies()` | Put Redis's own error reply in the `Err`, instead of a message built from `errno`. Usually wanted. |
| `no_writes()` | Refuse write commands. |
| `script_mode()` | Apply the protections Redis gives scripts, such as refusing `SHUTDOWN` and refusing writes when out of memory. |
| `verify_acl()` | Check the command against the calling user's ACL. |
| `verify_oom()` | Check for out of memory before running. |
| `replicate()` | Replicate the command to replicas and the AOF. |
| `replicate_to_replicas_only()`, `replicate_to_aof_only()` | Replicate to one target. |
| `dry_run()` | Check the command without running it (Redis 7.2 and later). |
| `resp(CallOptionResp)` | Ask for a `Resp2` (the default), `Resp3` or `Auto` reply. RESP3 needs Redis 7.0. |
| `build()` | Options for `call_ext`. |
| `build_blocking()` | Options for `call_blocking`. |

This example asks for a RESP3 reply and converts it:

```rust,ignore
{{#include ../../examples/call.rs:convert3}}
```

To pass a reply on unchanged, keeping every RESP3 detail, use
`ctx.reply_with_call_reply`:

```rust,ignore
{{#include ../../examples/call.rs:forward}}
```

## Blocking calls

`call_blocking` runs a command that may block, such as `BLPOP`. It needs
the Redis 7.2 floor or later. It returns a `PromiseCallReply`: `Resolved`
when the command finished right away, or `Future` when it blocked. For a
future, block the client, set an unblock handler and dispose of the handle:

```rust,ignore
{{#include ../../examples/call.rs:blocking}}
```

`call_blocking` is on `EventContext`, so it works from commands, timers and
events but not from a locked worker. It fails while the module is loading
or unloading. A pending unblock handler keeps the module loaded until it
runs.

## Calls the SDK refuses

The SDK refuses some calls before they reach Redis:

- Outside a transaction, `CLIENT PAUSE` and `FAILOVER` (other than
  `FAILOVER ABORT`) return
  `ERR calls cannot pause replication outside a transaction`. Redis 6.2 and
  later can abort when a pause starts in the middle of a callback that has
  already queued replication.
- A call with a replicate option fails without running while Redis pauses
  replication.
- Any call fails while key data is lent to a closure; see
  [Scoped borrows](keys.md#scoped-borrows).

In cluster mode on Redis 7.4 and later, the keys of a called command must
hash to the slot of the calling command's declared keys; see
[Cluster](cluster.md).
