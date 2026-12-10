# Cluster mode

In Redis Cluster, each key belongs to one of 16384 hash slots, and each
node serves some of them. Redis routes a command to a node by its keys, so
a module command must tell Redis which arguments are keys.

## Declare every key

Declare a command's keys with key specs or the first, last and step
positions; see [Commands](commands.md#key-specs). Redis then rejects a
command whose keys span slots with `CROSSSLOT` before it runs.

When no fixed pattern fits, register the command with the `getkeys-api`
flag and answer Redis's key position request yourself. From
[examples/keys_pos.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/keys_pos.rs):

```rust,ignore
{{#include ../../examples/keys_pos.rs:getkeys}}
```

`ctx.is_keys_position_request()` is `true` when Redis only wants the key
positions. Report each with `ctx.key_at_pos(i)` and return `NoReply`.

## Stay in the declared slot

In cluster mode on Redis 7.4 and later, Redis looks up every key a command
reaches in the slot of the command's declared keys, not in the key's own
slot. A key in another slot is silently read from and written to the wrong
place. This applies to `open_key`, `open_key_writable`, `ctx.call`, and to
notification handlers that run during a client's command.

So name every key the module creates or reaches during a command so that
it hashes to the declared key's slot, usually with the declared key's hash
tag (`{user:1}:index` beside `{user:1}`). The `cluster` module helps:

- `cluster::key_slot(&[u8])` returns a key's slot.
- `cluster::key_for_slot(slot)` returns a short key in that slot, the same
  on every server version.
- `cluster::SLOTS` is 16384.

```rust,ignore
{{#include ../../examples/keys_pos.rs:slots}}
```

`ctx.canonical_key_for_slot(slot)` returns the running server's own
canonical name for a slot. It needs Redis 7.4 and its names can differ
from `key_for_slot`, so pick one generator and keep it, since changing
generators changes stored key names.

On a cluster with more than one node, `ctx.call` also refuses a key that
another node serves.

## Other helpers

`ctx.get_command_keys(&args)` returns the positions of the keys in a
command line, as Redis finds them for routing and ACL checks (Redis 7.0).
`ctx.get_flags().contains(ContextFlags::CLUSTER)` tells whether the server
runs in cluster mode. A module that does not support cluster mode can
check it in `init` and refuse to load, as
[examples/keyspace_to_stream.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/keyspace_to_stream.rs)
does.

[Cluster mode](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/CLUSTER.md)
has the details and a reproduction.
