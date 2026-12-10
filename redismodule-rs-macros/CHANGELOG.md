# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Uses `syn` 3. The minimum supported Rust is 1.88.

## [3.0.0] - unreleased

Released with redis-module 3.0.0; see its changelog and docs/MIGRATING-3.0.md.

### Added

- `#[shutdown_event_handler]`, for the shutdown server event.

### Changed

- Public macros now use Syn 2 and a private SDK-owned metadata parser, removing
  `serde_syn` and their Syn 1 dependency. Existing braced metadata, typed/quoted
  names, explicit options, integer rules and generated registration names are
  preserved. Invalid metadata receives parser errors without changing module
  behavior; error wording may differ.

- Public documentation fixes inaccessible SDK/private-type links and the
  `RedisValue::OrderedMap` variant name; the SDK workspace is documented strictly
  in CI. Macro expansion is unchanged.

- `#[command]` handlers that panic reply `ERR command panicked: <message>` instead of aborting the server.
- Modules no longer need a direct `linkme` dependency for the registration attributes.
- The generated code needs redis-module 3.0: it calls the `unsafe` `Context::new`, the panic guard in `redis_module::panic`, and the `linkme` re-export.
- Edition 2024; `rust-version = "1.87"`. Depends on redis-module-common 0.1.2.

## [2.0.8](https://github.com/RedisLabsModules/redismodule-rs/compare/redis-module-macros-v2.0.7...redis-module-macros-v2.0.8) - 2026-05-04

### Fixed

- CI: Revamp the release pipeline, moving over to Trusted Publishing for all crates in the repository.
