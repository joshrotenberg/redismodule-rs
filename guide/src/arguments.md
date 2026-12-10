# Arguments and errors

A command handler receives its arguments as Redis strings and returns a
result. This chapter covers reading those arguments and turning failures
into error replies.

## `RedisString`

A handler receives its arguments as `Vec<RedisString>`. A `RedisString`
owns a Redis string object, which can hold any bytes, including NUL and
invalid UTF-8. The common accessors are:

| Method | Returns |
|---|---|
| `as_slice()` | The bytes, `&[u8]`. |
| `try_as_str()` | `Result<&str, RedisError>`, failing on invalid UTF-8. |
| `to_string_lossy()` | A `String`, with invalid UTF-8 replaced. |
| `parse_integer()`, `parse_unsigned_integer()`, `parse_float()` | The number, with Redis's parsing rules. |
| `parse_stream_id()` | A `RedisModuleStreamID`. |
| `len()`, `is_empty()` | The length in bytes. |

Create one with `ctx.create_string(...)`, which takes anything that converts
into `Vec<u8>`. A `RedisString` compares and hashes by its bytes, so it can be
a key in a `HashMap` or `BTreeSet` and looked up by a byte slice such as
`"NX".as_bytes()`. Lookups by `&str` do not compile, because `str` hashes
differently from `[u8]`.
`RedisString` is neither `Send` nor `Sync`: copy the bytes before handing
them to another thread.

## Parsing with `ArgCursor`

`ArgCursor` walks a slice of arguments and borrows from it, without copying.
Pass the slice after the command name. From
[examples/args.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/args.rs):

```rust,ignore
{{#include ../../examples/args.rs:cursor}}
```

The cursor's methods are:

| Method | Returns |
|---|---|
| `next_arg()` | `&RedisString` |
| `next_bytes()` | `&[u8]` |
| `next_str()` | `&str`, strict UTF-8 |
| `next_i64()`, `next_u64()`, `next_f64()` | The parsed number |
| `done()` | `Ok(())` if no arguments remain, otherwise `Err(RedisError::WrongArity)` |
| `remaining()` | The arguments not yet consumed |

A missing argument returns `Err(RedisError::WrongArity)`, so `?` turns it
into Redis's wrong-number-of-arguments reply. The references a cursor
returns borrow the argument vector, not the cursor, so they stay valid after
the cursor is dropped.

## Parsing with `NextArg`

The `NextArg` trait adds the same kind of methods to any iterator of owned
`RedisString`s. It is the style most examples use:

```rust,ignore
{{#include ../../examples/args.rs:next_arg}}
```

`NextArg` has `next_arg()`, which returns an owned `RedisString`,
`next_string()`, `next_i64()`, `next_u64()`, `next_f64()` and `done()`.
`next_string()` converts invalid UTF-8 lossily. For strict text, bind the
`RedisString` from `next_arg()` and call `try_as_str()` on it, or use
`ArgCursor::next_str()`.

## Pure parsers

Parsing logic that does not need Redis can live in an ordinary function that
takes `&[u8]`. Unit tests and fuzzers can then exercise it without a server;
see [Testing](testing.md#test-a-parser-without-redis).

## Errors

A handler returns `RedisResult`, which is `Result<RedisValue, RedisError>`.
`RedisError` has four variants:

| Variant | Reply |
|---|---|
| `WrongArity` | Redis's wrong-number-of-arguments error for the command. |
| `WrongType` | Redis's `WRONGTYPE` error. |
| `Str(&'static str)` | The text as given. |
| `String(String)` | The text as given. |

Redis treats the first word of an error as its error code, and the SDK sends
`Str` and `String` text unchanged. Start messages with a code, usually
`ERR`, as in `RedisError::Str("ERR expected COUNT")`. A client sees
`RedisError::Str("CUSTOM detail")` as an error with the code `CUSTOM`.

`RedisError` converts from the standard library errors that `?` commonly
meets, such as `ParseIntError`, `Utf8Error`, `TryFromIntError` and
`std::io::Error`. Each becomes `ERR <message>`. For any other error type
that implements `Display`, including `anyhow::Error`, use
`.map_err(RedisError::from_error)?`.

To put an error inside an array or map reply, use the `RedisValue::Error` and
`RedisValue::StaticError` variants instead; see [Replies](replies.md).
