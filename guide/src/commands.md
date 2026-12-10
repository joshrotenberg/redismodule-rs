# Commands

A module registers commands in three ways, which can be mixed in one module:

- legacy tuples in the `commands` list of `redis_module!`;
- `CommandBuilder` values, created with `redis_command!`, in the same list or
  registered from `init`;
- functions marked with the `#[command]` attribute from `redis-module-macros`.

Every handler has the signature
`fn(&Context, Vec<RedisString>) -> RedisResult`. The SDK wraps each one in a
generated C callback with a panic guard.

## Legacy tuples

A tuple lists the command name, handler, flags, key positions and ACL
categories:

```rust,ignore
["hello.mul", hello_mul, "", 0, 0, 0, ""],
["string.set", string_set, "write fast deny-oom", 1, 1, 1, ""],
```

- **Flags** are a space-separated string of Redis command flags, such as
  `write`, `readonly`, `fast`, `deny-oom`, `deny-script`, `admin`,
  `may-replicate`, `getkeys-api` or `no-cluster`. The macro checks the
  string at compile time.
- **First key, last key, step** give the positions of the key arguments,
  counting the command name as position 0. `1, 1, 1` means one key at
  position 1. `0, 0, 0` means no keys. A negative last key counts from the
  end, so `1, -1, 2` means every second argument from position 1.
- **ACL categories** are the required categories, as a string such as
  `"read fast"`, an `AclCategory` or a `vec![...]` of them. An optional
  eighth element lists optional categories, which the server may refuse
  without failing the load.

Flag the commands that write data `write`, and the ones that only read
`readonly`. Redis uses these flags to refuse writes on replicas, to postpone
writes during a write pause, and in scripts and transactions.

## The command builder

`redis_command!(name, handler)` returns a `CommandBuilder`. Builders can
appear in the same `commands` list as tuples.
[examples/database.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/database.rs)
mixes the two:

```rust,ignore
{{#include ../../examples/database.rs:commands}}
```

A builder starts with no flags, no keys and no ACL categories. Flags
accumulate; key and ACL settings replace the previous value. From
[examples/command_builder.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/command_builder.rs):

```rust,ignore
{{#include ../../examples/command_builder.rs:builder}}
```

The settings are:

| Method | Effect |
|---|---|
| `.flags(CommandFlags::...)` | Adds flags, combined with `\|`. |
| `.read_only()`, `.write()`, `.deny_script()`, `.fast()` | Shorthands for common flags. |
| `.key(position)` | One key argument. |
| `.keys(KeyRange::new(first).last(last).step(step))` | A range of key arguments. |
| `.acl_categories(...)` | Required ACL categories. The load fails if Redis refuses them. |
| `.optional_acl_categories(...)` | Categories tried alongside the required set. If Redis refuses them, the SDK logs a warning and registers the required set alone. |
| `.summary`, `.complexity`, `.since`, `.history`, `.tip`, `.arity`, `.key_spec`, `.arg` | Command info that `COMMAND DOCS` and `COMMAND INFO` report. Needs Redis 7.0. |

`CommandFlags` has a constant for every Redis command flag: `WRITE`,
`READ_ONLY`, `ADMIN`, `DENY_OOM`, `DENY_SCRIPT`, `ALLOW_LOADING`, `PUBSUB`,
`RANDOM`, `BLOCKING`, `ALLOW_STALE`, `NO_MONITOR`, `NO_SLOWLOG`, `FAST`,
`NO_AUTH`, `MAY_REPLICATE`, `GETKEYS_API`, `GETCHANNELS_API`, `NO_CLUSTER`,
`NO_MANDATORY_KEYS`, `ALLOW_BUSY`, `INTERNAL` and `TOUCHES_ARBITRARY_KEYS`.

The builder checks everything before it registers anything. Empty names or
names with NUL bytes, invalid key ranges, unknown flag bits and empty
optional category lists fail the load with a message in the Redis log.

`arity` is the exact number of arguments including the command name, or, if
negative, the minimum. With `.arity(...)` set, Redis rejects calls with the
wrong count before the handler runs. Without it, handlers check their own
argument counts.

To register a builder from `init`, call `.register(ctx)` with the
`RegistrationContext`; see
[Module lifecycle and contexts](lifecycle.md#registering-in-init).

## Subcommands

`CommandBuilder::container(name)` declares a command with subcommands, the
way `XGROUP CREATE` and `XGROUP DESTROY` are subcommands of `XGROUP`. Each
subcommand keeps its own flags, keys, ACL categories and metadata. From
[examples/subcommands.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/subcommands.rs):

```rust,ignore
{{#include ../../examples/subcommands.rs:container}}
```

Redis passes the container and subcommand names as the first two
arguments, so a subcommand handler skips two:

```rust,ignore
{{#include ../../examples/subcommands.rs:handler}}
```

Subcommands need Redis 7.0. A container must have at least one subcommand
and cannot have keys or ACL categories of its own, because Redis would grant
them to every subcommand. Subcommands cannot nest.

## Key specs

A key range tells Redis where the keys are. A key spec also says how the
command uses each key: read, write, overwrite, delete and so on. Redis uses
key specs for `COMMAND GETKEYSANDFLAGS`, for cluster routing and for the
`%R~` and `%W~` ACL key patterns, which let a user read some keys and write
others. Build one with `KeySpec::new`, from `redis_module::commands`:

```rust,ignore
KeySpec::new(
    Some("the key it reads".to_owned()),          // notes
    KeySpecFlags::READ_ONLY | KeySpecFlags::ACCESS,
    BeginSearch::new_index(1),                    // or BeginSearch::new_keyword(...)
    FindKeys::new_range(0, 1, 0),                 // last key, step, limit
)
```

`FindKeys::new_keys_num` describes commands that take a key count followed
by that many keys. The full `subcmd.documented` command in
`examples/subcommands.rs` sets every command info field, including an
argument description.

## Keys known only at runtime

Some commands find their keys by parsing their arguments. Flag them
`getkeys-api` (`CommandFlags::GETKEYS_API`), and when Redis asks for the key
positions, report them with `key_at_pos` instead of running the command:

```rust,ignore
{{#include ../../examples/command_builder.rs:keys_fn}}
```

```rust,ignore
{{#include ../../examples/command_builder.rs:dynamic}}
```

`key_at_pos` refuses a position outside the arguments.

## The `#[command]` attribute

The `#[command]` attribute registers a function with full command info,
written as a structure. The command name defaults to the function name.
From
[examples/proc_macro_commands.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/proc_macro_commands.rs):

```rust,ignore
{{#include ../../examples/proc_macro_commands.rs:command_attr}}
```

Attribute commands register automatically; they do not appear in the
`commands` list. The attribute requires `flags`, `arity` and `key_spec`, and
also accepts `name`, `enterprise_flags`, `summary`, `complexity`, `since`,
`tips`, `args` and `acl_categories`. A `key_spec` uses `Index` or `Keyword`
to begin the search and `Range` or `Keynum` to find the keys. The attribute
needs Redis 7.0, since it sets command info.

## ACL categories

Commands can join Redis's built-in ACL categories, such as `read`, `write`
or `fast`. Setting categories on module commands needs Redis 7.2.

A module can also add categories of its own in the `acl_categories` field
of `redis_module!`, which needs Redis 7.4. On older servers the SDK logs a
warning and leaves those categories out of the optional sets. From
[examples/acl.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/acl.rs):

```rust,ignore
{{#include ../../examples/acl.rs:module}}
```

`AclCategory` has a variant for each built-in category, and converts from a
string with `AclCategory::from("name")`.
