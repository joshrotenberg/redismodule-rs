# Introduction

`redis-module` is a Rust SDK for writing
[Redis modules](https://redis.io/docs/latest/develop/reference/modules/).
A module is a shared library that Redis loads at startup or with
`MODULE LOAD`. It can add commands, data types, event handlers,
configuration settings and INFO sections to the server.

The SDK gives you:

- the `redis_module!` macro, which declares a module and registers what it
  provides when Redis loads it;
- safe wrappers over the Redis module API: contexts, keys, replies, calls,
  blocked clients, timers, events, ACL checks and more;
- the raw bindings, under `redis_module::raw`, for the parts of the module API
  that have no wrapper yet.

This guide teaches the SDK from a first command up to shipping and upgrading
a module in production. Each chapter quotes code from the
[examples](https://github.com/joshrotenberg/redismodule-rs/tree/master/examples)
directory, which the repository builds and tests against real Redis servers,
and links to the full source.

## 3.0 and 2.x

This repository is a fork of
[RedisLabsModules/redismodule-rs](https://github.com/RedisLabsModules/redismodule-rs).
Version 3.0 keeps the shape of 2.x: a module still declares itself with
`redis_module!` and handlers still take `&Context`. What changes is what safe
code can get wrong:

- open keys survive keyspace changes the SDK makes, instead of pointing at
  freed memory;
- key data is lent to closures, and the SDK refuses calls and other key
  operations while a closure holds it;
- each blocked client gets exactly one reply;
- panics in commands and callbacks become error replies or log lines instead
  of unwinding into Redis;
- a module picks the oldest Redis it supports at compile time;
- `CommandBuilder` registers subcommands, key specs and ACL categories.

A 2.x module needs source changes to build against 3.0.
[Migrating from 2.x](migrating.md) summarizes them, and
[CHANGES-FROM-UPSTREAM.md](https://github.com/joshrotenberg/redismodule-rs/blob/master/CHANGES-FROM-UPSTREAM.md)
lists every change with the upstream issue it relates to.

## Compatibility floors

A module chooses the oldest Redis version it supports, from 6.0 up, with a
Cargo feature. The SDK then assumes the module API of that version. An API
added after the floor returns an error when the running server lacks it,
instead of crashing.
[Installation](installation.md#choose-a-compatibility-floor) shows how to
select a floor.

Some features need a newer server than the floor you build for. The guide
names the Redis version a feature needs where it matters, for example
"Redis 7.0 or later" for module configurations.

## Other documentation

The guide teaches the essentials of each topic and links to the deeper notes
in the repository's
[docs](https://github.com/joshrotenberg/redismodule-rs/tree/master/docs)
directory. For the full API, build the crate documentation from the same
revision as your dependency with `cargo doc --open`. The pages on docs.rs
describe the upstream 2.x releases, not this fork. The
[module API reference](https://redis.io/docs/latest/develop/reference/modules/modules-api-ref/)
documents the native functions the SDK wraps.
