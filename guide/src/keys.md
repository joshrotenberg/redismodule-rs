# Working with keys

A module reads and writes the keyspace in two ways. It can open a key and
use the low-level key API, which is fast and avoids parsing a command. Or it
can run a Redis command with `ctx.call`, covered in
[Calling commands](calling.md). This chapter covers the key API.

## Opening a key

Every runtime context can open keys:

| Method | Returns |
|---|---|
| `ctx.open_key(&name)` | `RedisKey`, read-only |
| `ctx.open_key_writable(&name)` | `RedisKeyWritable` |
| `ctx.open_key_with_flags(&name, flags)` | `RedisKey` |
| `ctx.open_key_writable_with_flags(&name, flags)` | `RedisKeyWritable` |

Opening a missing key is not an error. The handle reports
`KeyType::Empty`, and reads return `None`.

`key.key_type()` returns a `KeyType`: `Empty`, `String`, `List`, `Hash`,
`Set`, `ZSet`, `Module`, `Stream`, `Array` (Redis 8.8) or `Unknown`. Check
it before an operation that only fits one type, and return
`RedisError::WrongType` otherwise. From
[examples/lists.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/lists.rs):

```rust,ignore
{{#include ../../examples/lists.rs:check_list}}
```

`KeyFlags` changes how opening behaves. The flags are `NOTOUCH` (leave the
LRU and LFU alone), `NONOTIFY` (no keyspace event on a miss), `NOSTATS`
(leave hit and miss counters alone), `NOEXPIRE` (do not delete a lazily
expired key), `NOEFFECTS` (all of these), `ACCESS_EXPIRED` and
`ACCESS_TRIMMED`. Each flag needs a Redis version that supports it.

## How long a key handle lives

A key handle borrows the context that opened it, so the compiler stops it
from outliving the callback or the worker lock guard. Dropping the handle
closes the key. Copy anything you need into owned Rust values before the
callback returns.

A handle stays valid when the keyspace changes under it. A `ctx.call`,
`yield_now`, a keyspace notification, a scan, or a write through another
handle can delete or replace the value, so the SDK closes the native key
before each of these and the handle re-opens it on its next use. The
handle then sees the key as a fresh open would. A write after a call that
deleted the key creates it again. A stream iterator cannot re-open, and
panics on its next step after such a change.

## Strings

`read()` copies a string value into a `Vec<u8>`. It returns `None` for a
missing key and `Some(Vec::new())` for an empty string. From
[examples/string.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/string.rs):

```rust,ignore
{{#include ../../examples/string.rs:get}}
```

To write, use `with_string_dma` on a writable key. It hands a closure direct
access to the value's buffer through `StringDMA`, which has `write(&[u8])`
to replace the value and `append(&[u8])` to add to it:

```rust,ignore
{{#include ../../examples/string.rs:set}}
```

`write(&str)` on a writable key is a shorter way to set a text value.
`delete()` and `unlink()` remove a key and return whether it held a value;
`unlink()` frees the value in the background:

```rust,ignore
{{#include ../../examples/string.rs:del}}
```

## Scoped borrows

Three methods lend a key's data to a closure instead of returning a
reference: `with_string_dma`, `RedisKey::with_value` and
`RedisKeyWritable::with_value_mut` (the last two are for
[native types](native-types.md)). The closure must be `Send`, so it cannot
capture the context, a key handle or a `RedisString`. That is why the `set`
example takes `value.as_slice()` before the closure.

While the closure runs, nothing may change the key, or the borrowed data
could move. The SDK enforces this on the current thread. Calls and key
operations that return a `Result` fail with
`ERR key data is lent to a closure; finish it before using keys or commands`,
and operations that cannot return an error, such as opening a key, panic.
Return the data you need from the closure and act on it afterwards.

Writing to an empty key creates it, and Redis raises the `new` keyspace
event during the write. If your module subscribes to that event, its
handler runs while the data is still lent, so the handler's calls fail.

`read_borrowed` and `as_string_dma` are `unsafe` versions that return a
reference instead. Their safety sections list what must not happen while
the reference is live.

## Hashes

`hash_set(field, value)` sets one field and returns
`Result<usize, RedisError>`. `hash_del(field)` removes one. Both take the
field as `&str`, which cannot contain NUL; use `hash_set_by_string` and
`hash_del_by_string` for binary field names. From
[examples/hash.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/hash.rs):

```rust,ignore
{{#include ../../examples/hash.rs:set}}
```

`hash_get` and `hash_get_by_string` read one field, returning
`Option<RedisString>`. `hash_get_multi(&fields)` reads several at once and
returns `None` for a missing key. From
[examples/response.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/response.rs):

```rust,ignore
{{#include ../../examples/response.rs:mget}}
```

## Lists

`list_push_head` and `list_push_tail` take a `RedisString` and return
`Status`, creating the list if it is missing. `list_pop_head` and
`list_pop_tail` return `Option<RedisString>`. From
[examples/lists.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/lists.rs):

```rust,ignore
{{#include ../../examples/lists.rs:push_head}}
```

The example ends with `replicated(ctx)`, because key API writes are not
replicated or written to the AOF by themselves. See
[Replication](replication.md).

## Expiry

`set_expire(Duration)` sets a key's time to live and `remove_expire()`
clears it. Sub-millisecond precision is dropped, and the key must exist.
From
[examples/expire.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/expire.rs):

```rust,ignore
{{#include ../../examples/expire.rs:expire}}
```

Like other key API writes, an expiry is not propagated. A real command
would also replicate itself. This example keeps to the key API.

## Streams

`get_stream_iterator(reverse)` and
`get_stream_range_iterator(from, to, exclusive, reverse)` return a
`StreamIterator`. As an `Iterator` it yields `StreamRecord` values, each with
an `id` and its `fields`. `next_entry()` walks one entry's fields without
collecting them. `trim_stream_by_id(id, approximate)` on a writable key
removes entries older than `id`. From
[examples/stream.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/stream.rs):

```rust,ignore
{{#include ../../examples/stream.rs:read_from}}
```

The read happens in its own block, so the iterator and the read handle end
before the key is opened for writing.

## Sets and sorted sets

The SDK has no key API for sets or sorted sets. Redis has no module API
for sets, and the sorted set functions are not wrapped yet. Use
`ctx.call` with commands such as `SADD`, `SMEMBERS`, `ZADD` and `ZRANGE`.
[API coverage](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/API-COVERAGE.md)
lists which parts of the module API the SDK wraps.

## Scanning

`KeysCursor` scans the whole database. Each call to `scan` visits a batch
of keys and returns `false` once the scan is done. From
[examples/scan_keys.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/scan_keys.rs):

```rust,ignore
{{#include ../../examples/scan_keys.rs:scan_keys}}
```

Do not open keys from the callback. Before Redis 7.2 that panics, because
the server cannot honor `NOEXPIRE` there. Collect the names and open the
keys after the scan. Scans also refuse `select_db` and `with_db`.

`ScanKeyCursor` scans the fields of one hash, set or sorted set. It takes
ownership of an open key. `for_each` runs the scan to the end:

```rust,ignore
{{#include ../../examples/scan_keys.rs:scan_key}}
```
