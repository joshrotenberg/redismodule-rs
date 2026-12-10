# INFO sections

A module can add its own sections to `INFO`. Redis calls the module's INFO
handler when a client asks for the module's sections, as with
`INFO <module name>`, and when it writes a crash report.

## Writing a handler

Mark one function with `#[info_command_handler]`, or name it in
`redis_module!`'s `info:` field. It takes an `InfoContext` and a
`for_crash_report` flag. Build the output with `ctx.builder()`. From
[examples/info_handler_builder.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/info_handler_builder.rs):

```rust,ignore
{{#include ../../examples/info_handler_builder.rs:handler}}
```

The builder chains `add_section`, `field`, and optionally `add_dictionary`
with `build_dictionary`, then closes with `build_section` and `build_info`.
Redis prefixes names with the module name, so after one `record` command
the example's field appears in `INFO info_handler_builder` as
`info_handler_builder_recorded:1`.

For a fixed shape, derive `InfoSection` on a struct and pass a value to
`ctx.build_one_section`. From
[examples/info_handler_struct.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/info_handler_struct.rs):

```rust,ignore
{{#include ../../examples/info_handler_struct.rs}}
```

## What a handler may touch

`InfoContext` is not a runtime context. It cannot call commands, open keys,
or lock a `RedisGILGuard`; `RedisGILGuard::lock(info_ctx)` does not compile.
Keep the values INFO reports in atomics or other Rust synchronization, and
update them from commands, events or workers.

When `for_crash_report` is `true`, Redis is writing a crash report and may
have stopped in the middle of anything, including while a lock is held.
Return early rather than read shared state, as the example does.

## Reading server INFO

`ctx.server_info(section)` runs `INFO` for one section and returns a
value whose `field(name)` gives `Option<RedisString>`. From
[examples/info.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/info.rs):

```rust,ignore
{{#include ../../examples/info.rs:server_info}}
```

Asking for the module's own section this way runs the module's INFO
handler before `server_info` returns.

[INFO handler state access](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/INFO-HANDLERS.md)
explains the limits on handler state in more detail.
