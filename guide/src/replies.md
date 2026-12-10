# Replies

A handler returns `RedisResult`, which is `Result<RedisValue, RedisError>`.
The SDK turns the value into a reply. Returning `Err` sends an error reply,
as described in [Arguments and errors](arguments.md#errors).

## Reply values

| Variant | Reply |
|---|---|
| `SimpleStringStatic(&'static str)`, `SimpleString(String)` | Simple string, such as `+OK` |
| `BulkString(String)`, `BulkRedisString(RedisString)`, `StringBuffer(Vec<u8>)` | Bulk string |
| `Integer(i64)` | Integer |
| `Float(f64)` | Double |
| `Bool(bool)` | Boolean |
| `BigNumber(String)` | Big number |
| `VerbatimString((VerbatimStringFormat, Vec<u8>))` | Verbatim string |
| `Array(Vec<RedisValue>)` | Array |
| `Map`, `OrderedMap`, `InsertionOrderedMap` | Map |
| `Set`, `OrderedSet` | Set |
| `StaticError(&'static str)`, `Error(String)` | Error |
| `Null` | Null bulk string |
| `NullArray` | Null array |
| `NoReply` | Nothing |

Many Rust types convert with `.into()`: `i64`, `usize`, `bool`, `f64`,
`String`, `&str`, `Vec<u8>`, `RedisString`, `Option<T>` (with `None`
becoming `Null`), `()` (also `Null`), `Vec<T>`, `HashMap`, `BTreeMap`,
`HashSet` and `BTreeSet`.

## RESP2 and RESP3

`Bool`, `Float`, `BigNumber`, `VerbatimString`, maps and sets are RESP3
types. The SDK sends the RESP3 form to a RESP3 client and a fallback to a
RESP2 client:

| Variant | RESP2 reply |
|---|---|
| `Bool` | Integer 1 or 0 |
| `Float`, `BigNumber`, `VerbatimString` | Bulk string |
| Maps | Flat array of keys and values |
| Sets | Array |

Redis before 7.0 lacks the module API for these types, so there every
client gets the RESP2 form.

## Maps and sets

The map and set variants differ in the order of their entries:

- `Map` and `Set` reply in hash order.
- `OrderedMap` and `OrderedSet` reply sorted.
- `InsertionOrderedMap` replies in the order you give.

Map keys and set members are `RedisValueKey` values: `Integer`, `String`
and `BulkString` (bulk strings), `BulkRedisString`, `Bool` and
`SimpleString`. From
[examples/response.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/response.rs):

```rust,ignore
{{#include ../../examples/response.rs:ordered}}
```

From
[examples/reply_types.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/reply_types.rs):

```rust,ignore
{{#include ../../examples/reply_types.rs:set}}
```

## Nulls

`Null` is a null bulk string (`$-1` in RESP2) and `NullArray` is a null
array (`*-1`). RESP3 has one null for both. Use `NullArray` where a client
expects an absent array, as with stream replies. Both can appear inside an
array or a map:

```rust,ignore
{{#include ../../examples/reply_types.rs:nulls}}
```

## Verbatim strings

A verbatim string carries a three-letter format such as `txt` or `mkd`.
`VerbatimStringFormat` converts from a `&str` with `try_into`:

```rust,ignore
{{#include ../../examples/reply_types.rs:verbatim}}
```

## Errors inside a reply

Returning `Err` replaces the whole reply with an error. To report one
failed item in an array or map, use `RedisValue::Error` or
`RedisValue::StaticError` as an element:

```rust,ignore
{{#include ../../examples/response.rs:errors_in_array}}
```

## Deriving replies

`#[derive(RedisValue)]` converts a struct into an `OrderedMap` with the
field names as keys. On an enum it converts whichever variant is present.
`#[RedisValueAttr{flatten: true}]` merges a field's own fields into the
parent map. From
[examples/proc_macro_commands.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/proc_macro_commands.rs):

```rust,ignore
{{#include ../../examples/proc_macro_commands.rs:derive}}
```

A handler registered with `#[command]` may return
`Result<T, RedisError>` for any `T` that converts into `RedisValue`, such as
a derived type.

## Replying directly

A handler can also write its reply through the context and return
`RedisValue::NoReply`:

| Method | Writes |
|---|---|
| `ctx.reply(result)` | A `RedisResult`, as if returned |
| `ctx.reply_simple_string(&str)` | A simple string |
| `ctx.reply_error_string(&str)` | An error |
| `ctx.reply_with_key(RedisValueKey)` | One key value |
| `ctx.reply_with_call_reply(&CallResult)` | A reply from `call_ext`, forwarded as Redis sent it |

A command sends exactly one reply. Once a direct reply succeeds, the SDK
refuses another one, and logs and drops a returned value other than
`NoReply`. `NoReply` at the top level writes nothing. Inside an array or map
it becomes null, because the aggregate already counts the element.

A blocked client replies later from another place; see
[Threads and blocking](threads.md).
[Command replies](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/COMMAND-REPLIES.md)
describes reply accounting in more depth, including replies from
key-blocking callbacks.
