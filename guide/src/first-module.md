# Your first module

This chapter builds the SDK's `hello` example as a crate of its own, loads it
into Redis and calls its command.

## Create the crate

```bash
cargo new --lib hello-module
cd hello-module
```

Edit `Cargo.toml`:

```toml
[package]
name = "hello-module"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
redis-module = { git = "https://github.com/joshrotenberg/redismodule-rs", tag = "v3.0.0-alpha.2" }
```

## Write the module

Replace `src/lib.rs` with the contents of
[examples/hello.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/hello.rs):

```rust,ignore
{{#include ../../examples/hello.rs}}
```

The file has two parts.

`hello_mul` is a command handler. Every handler has the same signature: it
takes a `&Context` and the command's arguments as a `Vec<RedisString>`, and
returns a `RedisResult`. The first argument is the command name itself, so
`hello.mul 3 4` arrives as `["hello.mul", "3", "4"]`. The handler parses the
remaining arguments as integers, appends their product, and converts the
`Vec<i64>` into a reply with `.into()`. Returning
`Err(RedisError::WrongArity)` sends Redis's standard wrong-number-of-arguments
error, and the `?` on `parse_integer` sends its parse error.

`redis_module!` declares the module. It generates the `RedisModule_OnLoad`
entry point that Redis calls when it loads the library:

- `name` is the module name that `MODULE LIST` shows and that `MODULE UNLOAD`
  takes. It can differ from the library's file name.
- `version` is an integer. `redis_module::module_version!()` derives it from
  the crate version as `major * 10000 + minor * 100 + patch`, so `0.1.0`
  becomes `100`. Prerelease versions are rejected at compile time.
- `allocator` makes Rust allocate through Redis's allocator, so Redis's memory
  accounting includes the module.
- `data_types` lists native data types; `hello` has none.
- `commands` lists the commands to register. Each entry here is a legacy
  tuple: the name, the handler, the flags, the first key, last key and key
  step, and the ACL categories. [Commands](commands.md) covers these fields
  and the builder alternative.

## Build and load it

```bash
cargo build
```

Cargo names the library after the crate, with hyphens replaced by
underscores: `target/debug/libhello_module.so` on Linux and
`target/debug/libhello_module.dylib` on macOS. Check the file name Cargo
produced rather than guessing it.

Start a server that loads it:

```bash
redis-server --loadmodule ./target/debug/libhello_module.so
```

or load it into a running server:

```text
MODULE LOAD /absolute/path/to/libhello_module.so
```

## Call it

```text
$ redis-cli hello.mul 31 11
1) (integer) 31
2) (integer) 11
3) (integer) 341
$ redis-cli hello.mul 3 x
(error) ERR Couldn't parse as integer
$ redis-cli hello.mul
(error) ERR wrong number of arguments for 'hello.mul' command
$ redis-cli MODULE LIST
1) 1) "name"
   2) "hello"
   3) "ver"
   4) (integer) 100
   ...
```

## Run the examples from the SDK repository

Every example in the repository is a module. From a clone:

```bash
cargo build --example hello
redis-server --loadmodule ./target/debug/examples/libhello.so   # libhello.dylib on macOS
```

The examples that use Redis 7.2 APIs build only with a 7.2 or later floor:

```bash
cargo build --examples --no-default-features --features min-redis-compatibility-version-7-2
```

## Next steps

- [Module lifecycle and contexts](lifecycle.md) explains what runs when
  Redis loads the module and which context each callback receives.
- [Commands](commands.md) and [Arguments and errors](arguments.md) cover
  registration and input handling in depth.
