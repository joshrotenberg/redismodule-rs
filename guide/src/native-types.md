# Native data types

A native type stores a Rust value in a key. Redis keeps the value in memory,
saves it in RDB files, frees it when the key goes away, and calls back into
the module for the rest. The SDK generates the native callbacks, so a module
writes no `extern "C"` code, and each callback runs inside a panic guard.

The examples here come from
[examples/native_type.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/native_type.rs),
which stores a text note.

## Implement `NativeType`

`NativeType` has two required methods: `rdb_load` reads a value from an RDB
file and `rdb_save` writes it. The type must be `Send + 'static`, because
Redis can free values on a background thread.

```rust,ignore
{{#include ../../examples/native_type.rs:native_type}}
```

`RdbReader` and `RdbWriter` read and write numbers (`read_unsigned`,
`read_signed`, `read_double`, `read_float`), text (`read_string`) and bytes
(`read_string_buffer`, `write_slice`). The read methods return a `Result`.

`rdb_load` receives the encoding version the value was saved with. Return
an error for data you cannot read. Redis then treats the data as corrupt: a
`RESTORE` fails, and loading an RDB file or a full sync exits. `rdb_save`
must not panic, because Redis cannot be told that a save failed partway.

## Declare the type

Declare a `static RedisType` and list it in `redis_module!`'s `data_types`.

```rust,ignore
{{#include ../../examples/native_type.rs:register}}
```

```rust,ignore
{{#include ../../examples/native_type.rs:data_types}}
```

The name must be exactly 9 characters from `A-Z`, `a-z`, `0-9`, `-` and
`_`, and the encoding version between 0 and 1023. A `static` checks both at
compile time. The name is written into RDB files, so it must stay the same
across releases.

## Optional callbacks

Each optional callback is a trait plus a `with_` method on the `RedisType`.
Redis treats a missing callback differently from one that does nothing, so
the SDK registers a callback only when you call its method.

| Trait | Method | What Redis uses it for |
|---|---|---|
| `MemUsage` | `with_mem_usage` | `MEMORY USAGE`; without it Redis counts 0. |
| `CopyValue` | `with_copy` | `COPY`; return `None` to fail it. |
| `FreeEffort` | `with_free_effort` | Deciding whether to free the value in the background. |
| `Unlink` | `with_unlink` | A notice that the value is leaving the keyspace. |
| `DigestValue` | `with_digest` | `DEBUG DIGEST` and `DEBUG DIGEST-VALUE`. |
| `AofRewrite` | `with_aof_rewrite` | AOF rewrites without an RDB preamble. |
| `AuxData` | `with_aux` | Data saved once per RDB file, not per value. |
| `Defrag` | `with_defrag` | Active defragmentation of the value. |

Implement `AofRewrite` if the module may run with
`aof-use-rdb-preamble no`. Without it, Redis 8.10 and later fail such a
rewrite, and older releases crash the rewrite's child process. `emit` writes
one command:

```rust,ignore
{{#include ../../examples/native_type.rs:aof}}
```

`AuxData` saves module-wide data before or after the keyspace in an RDB
file, chosen by `AUX_SAVE_TRIGGERS`:

```rust,ignore
{{#include ../../examples/native_type.rs:aux}}
```

## Read and write values

`set_value(&TYPE, value)` stores a value in a writable key, replacing
whatever was there. `with_value(&TYPE, f)` lends the value to a closure and
returns `Ok(None)` for an empty key and `Err(RedisError::WrongType)` for a
key of another type:

```rust,ignore
{{#include ../../examples/native_type.rs:commands}}
```

`with_value_mut` lends a mutable reference. From
[examples/data_type.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/data_type.rs):

```rust,ignore
{{#include ../../examples/data_type.rs:with_value_mut}}
```

These closures follow the [scoped borrow rules](keys.md#scoped-borrows):
they must be `Send` and cannot call Redis or open keys.

## Defragmentation

`Defrag::defrag` moves a value's allocations during active defragmentation.
Return `DefragStatus::Done` when finished, or `DefragStatus::More` after
storing progress with `DefragContext::set_cursor`:

```rust,ignore
{{#include ../../examples/data_type.rs:defrag}}
```

For module-wide data, mark functions with `#[defrag_function]`,
`#[defrag_start_function]` and `#[defrag_end_function]`.
`#[defrag_function]` needs Redis 6.2 and the start and end functions need
Redis 8.0. On older servers they are never called and loading logs a
warning.

```rust,ignore
{{#include ../../examples/data_type.rs:global_defrag}}
```

## Handle truncated RDB files

Without `ModuleOptions::HANDLE_IO_ERRORS`, a read that runs out of data
during an RDB load aborts Redis inside the read, and `rdb_load` never sees
an error. Set the option in `init` in any module that registers a native
type:

```rust,ignore
use redis_module::{ModuleOptions, RedisString, RegistrationContext, Status};

fn init(ctx: &RegistrationContext<'_>, _args: &[RedisString]) -> Status {
    ctx.set_module_options(ModuleOptions::HANDLE_IO_ERRORS);
    Status::Ok
}
```

With the option, the failed read returns an error, which `?` passes up
from `rdb_load`. Redis also skips diskless loading on a replica while a
loaded module registers a type without the option.
[Native data types](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/NATIVE-TYPES.md)
covers the details, including an `aux_save` pitfall on Redis 7.2 and later.

## Unloading

Redis refuses `MODULE UNLOAD` for a module that registers native types. To
ship a new version of such a module, restart Redis. See
[Shipping and upgrading](shipping.md).
