# Shipping and upgrading

This chapter covers building a module for the servers that load it,
versioning it, and replacing it in a running server.

## Build for the target

A module is a native library loaded into the Redis process, so it must
match that process's CPU architecture and operating system, and on Linux
its C library (glibc or musl). The compatibility floor selects module APIs,
not the platform. Build in an environment that matches the deployment, and
check the result on the target before shipping.

- Build the release library with `cargo build --release --lib`. Confirm
  the output name; Cargo replaces hyphens in library names with
  underscores.
- Avoid `-C target-cpu=native` for a library that runs on other
  machines.
- Keep the lockfile, the exact build command, the features and the source
  revision with each artifact. Ship a checksum through a channel your users
  trust.
- Never enable `system-allocator-fallback` in a production build.

[Shipping a native module](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/SHIPPING-MODULES.md)
walks through a complete build, package and verification recipe.

## Versioning

The `version` in `redis_module!` is the integer `MODULE LIST` reports.
`redis_module::module_version!()` encodes the crate's version as
`major * 10000 + minor * 100 + patch`, so `1.2.3` becomes `10203`. Minor and
patch must be below 100, and prerelease versions do not compile.

A native type's encoding version is separate. Raise it when the RDB format
changes and keep `rdb_load` able to read every older version.

## Upgrading a loaded module

`MODULE UNLOAD` followed by `MODULE LOAD` can replace a module without a
restart. The pair is not atomic: the module's commands are missing in
between, and a failed load does not restore the old module. Keep the
previous artifact and its configuration ready.

Redis or the SDK refuses to unload a module while any of these remain:

- registered native types, which never unload; restart Redis instead
- pending timers, blocked clients, unblock handlers of blocking calls,
  pending post-notification jobs and event-loop one-shots
- module users or client identities the module created
- ACL rules that name one of the module's commands
- another module using an API this module exports
- a `deinit` that returns `Status::Err`

Cancel or finish that work through the module's own commands before
unloading. Dropping a `TimerHandle` does not stop its timer, so keep handles
to timers you may need to cancel. Canceling in `deinit` is too late,
because Redis checks timers before calling it.

Settings changed with `CONFIG SET` do not carry over to the new load.
Record them and pass them again, with `MODULE LOADEX ... CONFIG` or module
arguments. `IMMUTABLE` settings can only be set this way.

Use a new file path for each version rather than overwriting a library a
running server has mapped. Verify the version, the commands and the
configuration after the load.

## Make loading repeatable

Unloading a library does not reliably reset Rust statics; macOS in
particular can keep the image and reuse its state. Reset counters, caches
and flags in `init`. In `deinit`, stop new work first, then finish or
cancel what remains. Stop worker threads that use `MODULE_CONTEXT` before
unload: once the module is unloaded, `MODULE_CONTEXT.lock()` panics.

When `init` fails, clean up anything it started before returning
`Status::Err`. Redis does not call `deinit` after a failed load.

[Upgrading a loaded module](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/UPGRADING-MODULES.md)
covers each unload blocker, configuration replay and recovery.
