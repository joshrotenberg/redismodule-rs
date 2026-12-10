# Changes from upstream

This repository is a fork of
[RedisLabsModules/redismodule-rs](https://github.com/RedisLabsModules/redismodule-rs).
This file lists what it changes relative to upstream: the upstream issues and
pull requests each change relates to, the fixes for problems upstream has no
issue or pull request for, the additions, and the changes that break
compatibility. Commit hashes link to this repository's master, where each change
is one commit.

For what a module has to change, see [docs/MIGRATING-3.0.md](docs/MIGRATING-3.0.md).
For the same changes by version, see [CHANGELOG.md](CHANGELOG.md).

## Experimental asynchronous authentication

The optional `experimental-auth-redis-8-12-rc3` feature adds an auth-only owned
completion token and explicit credential copying (#216). Native blocking is
restricted to a prepared, source-controlled exact Linux amd64 executable
manifest for official Redis 8.12-rc3. An ordinary command measures the actual
running image; AUTH performs receipt/native consistency checks without hidden
image hashing. Missing or unapproved provenance refuses before native blocking
or starter invocation. A byte-identical artifact is equivalent; runtime hashing
does not establish every copy's historical source cleanliness.

Native-cookie finalization, producer and submission return ownership are
tracked separately. SDK-owned async cleanup is retained through failures,
stale/late outcomes and synchronous replacement, and runs only from an explicit
ordinary-command reaper. Existing synchronous delivery is preserved. Deadlines
use the pinned runtime's monotonic clock and opaque timer IDs; unload requires
explicit cancellation/drain with no live native or user payload ownership. See
[authentication](docs/AUTHENTICATION.md) and the optional `auth_async` example.

## Synchronous authentication callbacks

`redis_module!` accepts an `auth` function path (#216). Its callback receives
borrowed binary credentials and a restricted `AuthContext`, then returns a
typed Accept, Deny or explicit NotHandled. Redis retains AUTH/HELLO parsing,
response ownership and fallback. The private native-auth admission checks the
active load, main thread, indexed client and loading/nested state without
exposing ordinary context capabilities or weakening command mutation guards.
Targets preserve created-user leases, pending-client admission and the existing
command-installed identity requirement for ACL handoff. Historical native-auth
records cannot prove live callback ownership. Panics and attachment errors deny
with fixed diagnostics; denial audit uses a secret-free object only after a
private fixed configuration read verifies positive retention. Unknown or disabled
retention skips the native audit call. Custom public errors are explicit and transfer manual native string
ownership to Redis. Explicit command-side preparation/drain and empty-registry
unload remain required. `drain_client_identities` reaches all retained records,
including no-consumer and removed-user installations, and reconciles lost
notifications only after native ID disappearance is verified. Indexed records
remain retained through close and a later drain attempt. See
[authentication](docs/AUTHENTICATION.md).

## Module users and client identity attachment

Created Redis module users are held in an SDK registry with opaque module/load
and monotonic generation identities (#216). Handle destruction does not call
Redis; explicit command-side removal frees native owners under the Redis lock.
Unload refuses users, identities and pending cleanup before deinit; empty unload
performs no client-affecting cleanup. Client attachment always installs native one-shot cleanup, including when
there is no consumer notification. Safe ACL-name handoff requires a live,
installed SDK subscription; unknown or foreign ownership is rejected before
native account lookup and identity changes. A caller can explicitly select a
created identity first. Cleanup accepts owned `Send` captures and
never fabricates a context for Redis's context-free callback. Refused unload
restores existing subscriptions. Consumers are deferred across native user and
command calls so they cannot free a user still borrowed by native attachment or
an ACL update. Client-affecting operations require a pointer-bound ordinary SDK command on an
indexed connection, without active native scopes, cleanup consumers or native
LOADING/ASYNC_LOADING flags. Events, blocked replies, internal calls, workers and
allow-busy callbacks are refused.
Revocation also requires actually installed SDK ownership and keeps closing
admission through native return.
Full ACL strings require verified Redis 7.4+, validate native quoting and use
Redis's transactional setter and omit secret-bearing parser diagnostics. Peer certificates are copied
to owned bytes and command arguments can be redacted. See
[the API guide](docs/AUTHENTICATION.md). Asynchronous authentication completion
remains separate.

## Adapted handler tests

`call_reply.echo` delegates its byte arguments and synchronous `ECHO` call to a
private shared body (#215). A separate dependency-free Rust workspace scripts
ordered call results and captures owned replies, with sticky mismatch failures.
The native wrapper retains registration and Redis argument ownership. Shared
fixtures check it through RESP2 and RESP3 on a real server. The harness is
compiled only by its own tests; production module builds import only the shared
body. This is an example prototype, not a public SDK API or support for running
unchanged `Context` handlers without Redis. See
[docs/TESTING-MODULES.md](docs/TESTING-MODULES.md#test-an-adapted-handler-without-redis).

## Main-thread timer creation

`EventContext::create_timer` requires Redis's actual main thread (#244). It
checks the OS thread before native API lookup or timer registry publication.
Holding the Redis lock on a worker does not protect native event-loop timer
registration from the main event loop. Worker-origin notifications now receive
an error and release callback captures and payloads immediately. The check does
not identify the main thread from `OnLoad`, which a worker can invoke.

The regression substitutes a counting native stub and an absent API on a locked
worker. Both paths check the exact refusal and owned-value drops, no native
call or callback firing, immediate unload and a clean reload. It never invokes
native timer registration on a worker. Main-thread creation and typed handle
contracts remain; see the [migration notes](docs/MIGRATING-3.0.md#timers-use-typed-handles).

## Scan callback state

`select_db` and `with_db` refuse database selection while a key or keyspace
scan callback runs on the thread (#241). Redis scans the original database's
dictionary but constructs later borrowed keys from the context's current
database. Keeping the selection fixed preserves that association.

SDK key opens and re-opens during keyspace scans require runtime `NOEXPIRE`
support, checked through `RedisModule_GetOpenKeyModesAll` (#242). Older Redis
versions ignore the flag and can expire a value the scan still holds. The
SDK panics before a native open or any re-opening side effects when the
capability is absent. Cleanup can run without repeating that refusal. Redis
7.2 and later retain protected opens; ordinary access resumes after scanning.

## Duplicate command replies

SDK command callbacks now count complete safe replies (#224 prototype). A
second `Context::reply*` call is refused before emission, a returned second
reply is dropped with a warning, and a panic after a complete safe reply is
logged without appending another reply. The frame stays linked through panic
recovery and matches nested invocations by context. `NoReply` sends nothing,
and failed call-reply forwarding does not consume the reply. Dropping a
blocked handle, replying directly and returning `NoReply` keeps the direct
reply. Worker-owned blocked replies keep their existing contract.

Key-blocking callbacks also route safe whole Context replies through their
existing owner. A complete direct root ends the wait, preserves returned
`NoReply`, and suppresses extra returned or panic bytes. Context emissions
cannot be typed-writer elements; use the existing writer methods. Only the
fixed native no-byte forwarding refusal releases its own readiness reservation
immediately. Timeout/preexisting claims remain owned. Unknown serializer
progress gets at most one private error attempt, without a wire-repair promise;
internal partial progress in `writer.value()` remains untracked.

Raw native calls and partial serialization remain outside the prototype;
the full issue remains open. docs/COMMAND-REPLIES.md records the boundary and
measurement procedure. No new streaming API is introduced.

## Server behaviors documented for modules

Three server behaviors that the SDK does not guard against are documented, with
reproductions (#225). In cluster mode, Redis 7.4 and later look up each key in
the slot of the running command's declared keys (`getKeySlot`), so keys a
module reaches through `open_key` or `call`, from the command or a notification
callback, must share that slot; Redis 7.2 does not reuse the slot. A native
type without `ModuleOptions::HANDLE_IO_ERRORS` aborts Redis on a short read
during an RDB load, and the message names the key even with
`hide-user-data-from-log yes`. On Redis 7.2 and later, `rdbSaveSingleModuleAux`
returns without freeing a context that `aux_save` got through
`RedisModule_GetContextFromIO` when it wrote nothing; the context keeps the
execution nesting level raised, and after a `SAVE` Redis aborts on the next
write while AOF is on or a replica is attached, and on the next thread-safe
context lock. docs/CLUSTER.md and docs/NATIVE-TYPES.md describe them, and
rustdoc points to them. A search of upstream issues and pull requests on
2026-11-05 found no report of them.

## Unload while ACL rules name module commands

`MODULE UNLOAD` stopped the server when an ACL rule named one of the module's
commands (#221). From Redis 7.2, `moduleUnload` removes the commands and then
`ACLRecomputeCommandBitsFromCommandRulesAllUsers` reapplies each selector's
stored rules, asserting that `ACLSetSelector` accepts each one; a `+cmd`,
`-cmd`, `+cmd|sub`, `-cmd|sub` or `+cmd|arg` rule whose command is gone fails
the lookup, at the root or in a selector. Before 7.2 the unload keeps the
user's command bit, which no remaining command describes, and the next
description of the user, as `ACL LIST`, `ACL GETUSER` or `ACL SAVE` give,
panics with "No bitmap match". The generated unload hook now runs `ACL LIST`
before the other unload checks and refuses while a rule names a top level
command the SDK registered in this load (subcommand rules name their
container), matching names ASCII case-insensitively, and logs the user, the
rule and whether it is in a selector. When `ACL LIST` cannot be read, the hook
logs a warning and lets the unload go ahead: Redis asserts that the unload it
makes after rejecting a `MODULE LOADEX` configuration succeeds, and no rule can
name commands that did not exist before that load. Category rules are not
checked: categories a module adds stay registered after it unloads. Native
regressions refuse the unload for each rule form on the `hello` and
`subcommands` examples, keep the commands working, and unload and reload once
the rules are deleted; the hello regression also runs on Redis 6.0, 6.2 and
7.0. Upstream's unload hook has the same gap; no upstream issue or pull request
reports it.

## Replication during write pauses

`CLIENT PAUSE ... WRITE`, `FAILOVER` and `CLUSTER FAILOVER` pause replication.
A paused write command waits, but read-only commands, timers, server events and
workers keep running, and Redis 6.2 and later abort at an assertion when one of
them replicates: upstream's `replicate`, `replicate_verbatim` and calls with
the replicate flag queue the command without checking for the pause (#220).
The wrappers now refuse while `RedisModule_AvoidReplicaTraffic()` reports the
pause: `replicate` and `replicate_verbatim`, which now returns a `Status`,
return `Status::Err`, and both are `#[must_use]`; `call_ext` and
`call_blocking` with a replicate flag return an error without running the
command. Redis 6.0 does not abort, but its pause serves the same failovers and
the wrappers refuse there too. Redis replicates the rest of a transaction that
starts the pause, and postpones a transaction that queued a `write` or
`may-replicate` command during an earlier pause, so the wrappers let such a
command replicate when its client queued it in the running transaction.
Registration records which command callbacks carry those flags; a handler
also registered for a command without them loses the exemption. Read-only
commands, and commands that another command or a script calls, are refused in
a transaction too. Upstream has no issue or pull request for this.

## Calls from post-notification jobs during write pauses

Redis runs post-notification jobs after a transaction's `EXEC` and before it
propagates the transaction. A transaction that issues `CLIENT PAUSE ... WRITE`
itself may replicate its own writes, but any command run outside `EXEC` ends
that exemption, so a job's call, even a read without the replicate flag, makes
Redis 7.2 and later abort when they propagate the transaction (#231).
Upstream's `call` and `call_ext` run the command. While
`RedisModule_AvoidReplicaTraffic()` reports a pause, the SDK's calls from a
post-notification job now return an error without running the command. The
SDK cannot tell that transaction's jobs from others, so every job call is
refused during a pause, reads included. A client command run during a yield
ends the exemption too, such as a replica's `REPLCONF ACK`, so during a pause
a job's `yield_now` processes events and serves no clients. Upstream has no
issue or pull request for this.

## Calls that start a replica pause

Redis queues an execution unit's replication and propagates it after the unit
ends, and exempts a pause from its propagation assertion only when the pause
starts inside `EXEC` (#235). A module command, timer, event, worker or
keyspace callback that replicates and then runs `CLIENT PAUSE` or `FAILOVER`
makes Redis 6.2 and later abort. Post-notification jobs and blocking calls
exist from Redis 7.2, so a job that does so, and a blocking call's `SHUTDOWN`
that waits for a lagging replica, make 7.2 and later abort. From Redis 7.0 the
queue also holds Redis's own deletion of an expired key the module opened,
which the module cannot see.
Upstream's `call` and `call_ext` run these commands. Outside a transaction the
SDK's calls now refuse `CLIENT PAUSE` in any mode and `FAILOVER` other than
`FAILOVER ABORT`, and its blocking calls `SHUTDOWN` without `NOW` or `ABORT`,
whether or not anything is queued; inside `EXEC` they run. Upstream has no
issue or pull request for this, as of a search on 2026-11-10.

## Unsigned integer arguments

`RedisString::parse_unsigned_integer`, which `NextArg::next_u64` and
`ArgCursor::next_u64` call, parsed with the signed parser and converted the
result, so it refused 9223372036854775808 through 18446744073709551615 (#222).
It now parses the string's bytes in Rust, with the grammar of Redis's signed
`string2ll` and the whole `u64` range, on every compatibility floor. It does
not use `RedisModule_StringToULongLong` (Redis 7.0+), which reads only up to
the first NUL and, when the signed parser fails, falls back to `strtoull`,
which accepts leading spaces and `+` and wraps some negative input. Negative
integers keep their own error. Upstream has no issue or pull request for this.

## Incremental stream entries and native pointer borrows

The existing stream iterator creates every field/value string in a
`StreamRecord`, even when a predicate can reject an entry after one field.
`next_entry` instead lends a `StreamEntry` with a copied ID and individual
owned field reads (#179 parts 1, 2 and 4). Its explicit skip and Drop use
`StreamIteratorNextField` with two null outputs, which advances without
creating returned strings. The iterator tracks remaining fields independently
of the handle, so forgetting one cannot make the next native ID read start in
field data. The legacy Iterator shares that state and still collects all
fields. An unexpected field failure stops further cursor advancement.

Key pointer access no longer needs an ownership round trip through
`to_raw_parts` and `from_raw_parts`: borrowing `as_ptr` accessors preserve the
key owner. They do not grant native access, transfer ownership or permit
mutation while iterating or while scoped key data is lent. The pointer is valid
until the next keyspace change, after which the SDK re-opens the key (#197).
`RedisString::parse_stream_id` uses native `StringToStreamID` where available,
without imposing a Rust text/grammar parser. Numeric IDs and range endpoints
follow Redis, while command-specific markers are separate. No AutoMemory
optimization is included; the producer-aware string-adoption path is retained,
and part 3 of #179 remains open.

## Module-author reference and macro packages

The remaining readiness documentation work (#169) adds rustdoc for key reads,
hash fields, list operations, expiry, typed call replies and server events.
Cursor examples compile with a `RedisString` key name, and the internal API
macro documents its input syntax with the current event callback contract.
Rustdoc points readers to guides in their pinned dependency source instead of
master. Both macro packages preserve the upstream author and add the fork
maintainer, include the unchanged BSD license, and the pre-release checklist
covers the shipping recipe's fixed source checkout.

## SDK error codes, expirations and callback diagnostics

SDK-generated failures now carry `ERR` or an existing specific Redis code
(#166). This includes argument and string parsing, key/stream operations,
configuration parsing and registration, command metadata, INFO builder errors,
logging initialization and missing-API result strings. Error text supplied by
module authors or forwarded from Redis is preserved, including custom codes.

`RedisKeyWritable::set_expire` checks conversion and current-time addition
before mutation, and uses `RedisModule_SetAbsExpire` when available (Redis 6.2+)
so the native setter cannot add time again. Redis 6.0 has only the relative
setter, so its later fresh clock reading can still differ at the extreme signed
boundary, for example after a wall-clock jump. No command is issued while a
key handle is open. Array, map and set call-reply formatting inserts each
separator. Typed enum registration refuses `BITFLAGS` instead of accepting a
configuration whose setter rejects combined values; enum module arguments
ignore ASCII case. The SDK crash-info dispatcher omits backtrace capture and
symbolization while preserving module callbacks and their crash-report flag.
This does not make arbitrary INFO callbacks async-signal-safe. These changes
correct the inherited implementations in this fork. A follow-up migration note
for #166 replaces the obsolete SDK-backtrace description with the retained
Redis crash diagnostics and module INFO callback contract.

## Scoped key data borrows

Upstream's `RedisKey::read` returns a slice into the string value,
`as_string_dma` a mutable view of it, and `get_value` a reference to a native
type's value, each borrowing only the key handle. `Context::call`, opening the
same key again, and string DMA through another handle (which can replace a
shared value) all take `&self`, so safe code could delete, replace or move the
value while still holding the borrow, a use after free (#162).

`read` now copies, and `with_value`, `with_value_mut` and `with_string_dma`
lend the data to a closure that must be `Send`. The context, key handles and
`RedisString` are not `Sync`, so such a closure cannot hold them. A context can
still be reached without a capture, for example a worker's lock guard kept in
a thread local, so while the closure runs the SDK also refuses calls, key
opening and scans, other key operations, `yield_now` and keyspace
notifications on that thread. The borrowing forms are `unsafe` with their
rules stated. A handle opened before another handle or a call deleted or
replaced the same key's value re-opens its key since #197.
Upstream has no issue or pull request for this.

## Key handles across keyspace changes

An open native key caches the value Redis looked up when it opened. Upstream's
`RedisKey` and `RedisKeyWritable` keep that pointer for their whole life, so a
call that deletes or rewrites the key, string DMA through a second handle
(which replaces an int- or embstr-encoded value), a pop that empties a list,
or `yield_now` left a handle pointing at freed memory, and dropping it closed
the native key, which from Redis 6.2 reads `key->value->type` (#197). The fork
registers the keys it opens on each thread and closes them before any such
operation, while their values are still valid (all of them for a call, the
same key's other handles for a change through one handle), and re-opens a
closed key on its next use. A
stream iterator panics after a change instead of continuing on a freed
iterator, a key scan callback cannot change the keyspace, and handles built
from raw parts panic when used after a change. Redis itself holds a key's value
in three more places, which closing the SDK's handles cannot fix (#205): a
keyspace scan closes the key it lent each callback, reading its value; a write
that creates a key raises the `new` event before storing the value; and a plain
open of an expired key a scan is using deletes its value. The fork refuses
keyspace changes from those callbacks and opens keys with `NOEXPIRE` during
such scans (Redis 7.2+). A client's write that creates a key raises the same
`new` event, and a subscriber that changes the key there still leaves Redis
on a freed value; only the SDK's own writes are guarded.

## The lists example

Upstream's `lists` example writes through the key API, which Redis does not
propagate, and never replicates, so a replica or the AOF missed its writes. It
also opened `LPOPRPUSH`'s source and destination as two handles when both name
the same key: popping a one-element list deletes the key, and the push then
went through the other handle to the freed list, a use after free that loses
the element or corrupts the heap (#168).
The example replicates each write verbatim and rotates a list given twice
through one handle, and tests cover both, with a replica. The handle hazard
itself is #197.

## Command containers and subcommands

Upstream has no wrapper for `RedisModule_CreateSubcommand`, and its command
macros always supply a handler, so a container such as `XGROUP` needed raw
bindings and a hand-written dispatcher without the SDK's panic guard (#178).
`CommandBuilder::container` declares a container, `.subcommand` registers
children with the same metadata and callback handling as top-level commands,
and `.summary`, `.arity`, `.complexity`, `.since`, `.history`, `.tip`,
`.key_spec` and `.arg` set the command info `COMMAND DOCS` and `COMMAND INFO`
report in one `SetCommandInfo` call (#208), refusing key specs that Redis
accepts but mishandles. Redis keeps a container's handler NULL and would call
it for any call to a container without subcommands, and for a call its arity
accepts without a subcommand, so registration refuses an empty container and a
container arity of 1 or -1, and refuses containers before Redis 7.0. Redis
grants a container's ACL categories to every subcommand, so a container cannot
have categories; each subcommand sets its own.

## Unusual input and stored values

Command names containing NUL are refused before call or replication arguments
are converted, rather than panicking through `CString::new(...).unwrap()`
(#165). `RuntimeContext::replicate` returns the native `Status` so a caller can
observe refusal; it previously discarded that result. Converting a native RESP3 map whose key is not a supported
`RedisValueKey`, or a set with an unsupported member, returns an error value
for that entire aggregate. Nested arrays and map values retain that error in
the aggregate's slot. Native reply forwarding remains available for callers
that need Redis's full representation.

Configuration-change event names are decoded with replacement characters for
invalid UTF-8, inside the callback's panic guard. `catch_panic` leaks caught
payloads because user-defined payload destructors can panic themselves. Mutex
configuration getters recover the guarded value from a poisoned lock, keeping
`CONFIG GET` and `CONFIG REWRITE` from silently substituting fallback values.
The poison flag itself is retained. `RedisModuleIO::read_string` rejects
invalid UTF-8; binary RDB strings use `read_string_buffer`. Upstream has no
issue or pull request for these changes.

## Redis 6.0 capability fallbacks

Keyspace subscriptions no longer require native flag enumeration (#167).
When `RedisModule_GetKeyspaceNotificationFlagsAll` is unavailable on older
Redis 6.0 servers, runtime subscriptions and `redis_module!` event handlers
pass the requested mask unchanged. `NotifyEvent::all()` includes all flags
known to the SDK; the server emits only events it implements. Native
subscription support remains required before module initialization.

`ThreadSafeContext::try_lock` and `DetachedContext::try_lock` return `None`
when `RedisModule_ThreadSafeContextTryLock` is unavailable, preserving their
nonblocking contract. Neither method falls back to a blocking acquisition.
Later Redis 6.0 patch releases backport both APIs, so missing-binding probes
cover the older-server paths as well as native version checks.

## Clients blocked on keys

`Context::block_client_on_keys` wraps key-based blocking with typed owned
private data (#177). A ready callback returns no value to keep waiting, or a
value/error to reply and unblock. Timeout, disconnect and null-handle paths
release the waiter once. Callbacks and data destructors cannot unwind into
Redis, including when a panic payload has a panicking destructor; owned
callback snapshots and a nonblocking mutex also protect reentrant cleanup.

`KeyBlockingTimeout` rejects negative and excessively large timeouts before
native registration, leaving conservative clock headroom. Scripts,
transactions and all module calls, including calls using `K`, receive
`Denied(data)` for an immediate fallback. Only indexed network clients can
wait, and an active SDK lifecycle binding is required: loading, unloading and
unbound custom-loader invocations are refused before native registration.
An existing lifecycle lease remains held through callbacks and captured data
destructors. The SDK blocking APIs refuse a second registration on the same
network client before it can overwrite the first native handle. The flag-aware
API requests deletion wakeups where available and otherwise reports ordinary
readiness behavior. Signaling and an independent owned copy of the callback's ready-key name are available as
context methods. Redis's blocked-client count prevents unload while a key
waiter remains. Upstream has no equivalent safe wrapper.

A callback can also write its reply directly through
`Context::key_blocking_reply` (#207), which counts the aggregates it opens.
The first write claims the reply, a second reply is refused or dropped, and a
reply the callback leaves incomplete, by returning early or panicking, is
finished with an error reply for each owed element, so the client stays in
sync. A ready callback whose nested `CLIENT UNBLOCK` unblocked its own client
no longer reports the client served, which released the native waiter twice;
the error Redis writes for `CLIENT UNBLOCK ... ERROR` is the one reply the
writer cannot count.

## Checked key positions

`Context::key_at_pos` was a safe function, but `RedisModule_KeyAtPos` checks
only that the position is positive, and Redis then reads the argument at each
reported position: `COMMAND GETKEYS` replies with `argv[pos + 2]`, and cluster
routing hashes `argv[pos]`. An off-by-one in a getkeys-api handler read past
the argument vector (#161); upstream marks it with a TODO. The SDK's command
callbacks now record the running command's context and argument count, and
**Breaking:** `key_at_pos` returns `Result<(), RedisError>`. In a
keys-position request it refuses a position outside 1 to the count minus one,
or any position when its context is not the running SDK command callback's,
so a hand-written callback nested inside an SDK command does not borrow the
outer count; outside one it does nothing, as Redis does.
`unsafe fn key_at_pos_unchecked` keeps the old behavior for callbacks
registered another way.

## Typed native data types

Upstream's `RedisType` takes a raw `RedisModuleTypeMethods`, and
`get_value::<T>` and `set_value::<T>` accept any `T`, checking only that the key
holds the native type. Safe code could store a `u8` and read it back as a
`String`, and the type's `free` then dropped a box of the wrong type. A type
used before registration had a null native type, which the check compared
equal to a string key's, so storing through it left Redis a value with a null
type that crashed the next `DEL`, `TYPE` or save. Values could hold
non-`Send` data although Redis frees them on lazyfree threads. The callbacks
were the module's own `extern "C"` functions, unguarded against panics, and
nothing required `rdb_load`, `rdb_save` and `free`, which Redis calls without
checking; the canonical `data_type` example left the RDB callbacks out
(#154, #155).

A type now implements `NativeType` and is declared as `RedisType<T>`; the SDK
generates every callback for `T`, inside a panic guard with a safe fallback,
and optional callbacks are traits registered only when the type asks for them.
`get_value` and `set_value` are typed by the `RedisType<T>`, `T` must be
`Send`, an unregistered type is refused, and a refused value is dropped. The
`data_type` example's swapped defrag start and end attributes are fixed. Upstream
has no issue or pull request for these.

## SDK crate orientation and native package identity

The crate overview introduces the module entry point, context views, keys,
replies and compatibility floors (#169 part 1). The README documents matching
Git pins and local workspace overrides, and the guides describe post-notification
unload guards and explicit raw ownership transitions. The root package adds the
fork maintainer while retaining its upstream authors.

`links = "redismodule"` identifies the SDK's native API stub to Cargo. Two
packages declaring that identity are rejected before linking; an upstream 2.x
package with no `links` declaration is not covered by that resolver check.
This does not change Redis's module loading or native API ABI.

## Configuration wrapper permissions

The `module_config_get` and `module_config_set` commands `redis_module!`
registers forward to `CONFIG GET` and `CONFIG SET`, but upstream registers them
with no command flags and calls `CONFIG` without ACL verification, so Redis ran
`CONFIG` for any user allowed the wrapper, including users denied `@admin`, and
for Lua scripts, which `CONFIG` refuses (#160). The wrappers now take
`CONFIG`'s flags (`admin deny-script allow-loading allow-stale`), so scripts
cannot call them, and its ACL categories `@admin` and `@dangerous` as optional
categories, set on Redis 7.2 and later; Redis derives no categories from a
module command's flags. They call `CONFIG` with the `C` flag, so a user
allowed a wrapper by name, or through `+@all`, still needs `CONFIG`
permission. Upstream has no issue or pull request for this.

## Event loop lifecycle

Redis keeps watched descriptors and pending one-shots across `MODULE UNLOAD`
and still calls their callbacks, which are in the module image; the SDK's
skip-without-a-context check only helps while that image stays mapped (#159).
`redis_module!` now binds the event loop to the module's lifecycle. A
successful unload stops watching every descriptor still watched after
`deinit`, and a failed load those it added; the descriptors stay open. Redis
has no way to cancel a one-shot, so unload is refused, before `deinit`, while
one is pending or a descriptor callback is running, and `add_one_shot` is
refused while the module loads or unloads, ordered against a concurrent unload
so one of them backs out. Modules with their own `RedisModule_OnLoad` keep the
unguarded behavior.

A panicking fd callback poisoned its mutex, and every later event skipped it
silently as if it were reentrant, so a readable callback that panicked before
draining its descriptor kept the main thread busy. Such a callback now stops
being watched, with a logged warning. Replacing or removing a callback dropped
it while the registry was locked, so a destructor that added or removed a
descriptor deadlocked; callbacks are now dropped after the registry is
unlocked, and the last reference after a callback ran is dropped inside the
panic guard. Upstream has no event loop wrapper.

## Null-array replies

`RedisValue::NullArray` uses `RedisModule_ReplyWithNullArray` at every SDK
floor (#180). RESP2 clients receive `*-1`, distinct from `Null`'s `$-1`;
RESP3 clients receive `_` for both. The variant also works as an array
element or map value, so stream-style replies can represent absent entry
fields without raw reply calls. Existing `None` and `()` conversions keep
using `Null`. Exhaustive matches on `RedisValue` need the new arm.

## Failed-load event subscriptions

Redis 6.x, 7.0.x and 7.2.0 to 7.2.3 do not remove keyspace or server-event
subscriptions when `RedisModule_OnLoad` fails, though they remove commands,
shared and used APIs and, from 7.0, configurations; Redis PR 12809 (7.2.4)
added the missing unsubscribe. A load that failed after subscribing left the
subscriptions pointing at the freed module and at code in an image Redis had
closed, so the next matching event could crash the server (#158).

The `redis_module!` load now records the server events it subscribes to, for
attribute and runtime handlers, and removes exactly those when the load fails.
Only those: on every Redis version, passing a null callback for an event the
module never subscribed to adds a listener with a null callback. Keyspace
subscriptions cannot be removed before Redis 8.2, so the load checks their
APIs before `init` and subscribes the `event_handlers` entries after it, as its
last step. A module that subscribes from `init` and then fails the load still
leaves that subscription behind on those servers. Upstream subscribes in the
same order as before and has no issue or pull request for this.

## Blocked-client replies

`ThreadSafeContext<BlockedClient>::reply` writes to the blocked client's reply
buffer without the Redis lock, which Redis allows from one thread at a time,
but upstream declares every `ThreadSafeContext` `Sync`, so two threads sharing
one through an `Arc` could write to that buffer at once. Only
`ThreadSafeContext<DetachedFromClient>` is `Sync` now (#157).

Dropping a plain `BlockedClient` called `UnblockClient` with no reply, so a
worker that returned early or panicked left its client waiting with no
timeout. The handle now replies `ERR the blocked client was released without a
reply` first, as `ReplyingBlockedClient` already did, unless the command that
blocked the client drops it on its own thread before returning: that command
sends its own reply, such as the error it returns with `?`, so it stays the
only one, and a `NoReply` it returns is replaced by the error. The SDK's
command callbacks record the running invocation for this. A second reply
through the same context is refused, since it would reach the client as the
reply to its next command. A wrong-arity error through the context called
`RedisModule_WrongArity`, which writes to the context's own client rather than
the blocked one and reads its command; it is now sent as
`ERR wrong number of arguments`. Upstream has no issue or pull request for
these.

## Reply stream alignment

`Context::reply` writes an array or map header with the element count and then
each element. A nested `RedisValue::NoReply` wrote nothing but was still
counted, so the client took the next command's reply as the missing element and
every later reply on the connection was shifted. It is now replied as null; a
top-level `NoReply` still sends nothing (#153).

`RedisValue::BigNumber` text went to `RedisModule_ReplyWithBigNumber` as is,
and Redis writes a RESP3 big number without a length, so CR or LF in the text
injected replies, at the top level as well as inside an aggregate. Text other
than an optional `-` followed by decimal digits is now replied as an error, at
every compatibility floor and for RESP2 clients too, so the result does not
depend on the protocol. Upstream has the same behavior for both and no issue or
pull request for either.

## Byte borrows for native string collections

`RedisString` implements `Borrow<[u8]>` instead of `Borrow<str>` (#164).
Its existing hash consumes a byte slice, and equality/order now compare those
same byte slices. The borrowed bytes therefore share those collection
semantics without a lossy invalid-UTF-8 placeholder. Text queries use
`as_bytes()`; queries can also contain NUL or invalid UTF-8. Rust slice ordering
also avoids truncating a large prefix-length difference through the native
comparator's `int` result.

## Recoverable Redis allocation

`RedisAlloc` prefers `RedisModule_TryAlloc` when available (Redis 7.0+)
(#163). A refused allocation returns null, so `Vec::try_reserve` can report
failure. The existing inherited Rust growth and zeroing paths use this same
choice; growth allocates, copies and frees rather than calling native
`Realloc`. A failed growth preserves the old allocation. Older servers still
use aborting `RedisModule_Alloc`. Infallible Rust allocations can still abort,
and no `maxmemory` or application budget policy is added.

The conservative native alignment is one word. Layouts above that use the
existing header/padding path, so a Redis size prefix cannot misalign a
16-byte Rust value. Native realloc/calloc optimizations are separate work.

## Main-thread yielding

`yield_now` belongs to `EventContext`, which command contexts also expose
(#156). It is no longer available through `RuntimeContext`, `WorkerContext`,
`ContextGuard` or `DetachedContextGuard`: native yielding may release a
worker's Redis lock while its borrowed data remains live. Main-thread calls
keep the same flags, busy-reply handling and missing-API error. Commands and
events invoked synchronously by workers return an error before native yield.
The existing OS main-thread query verifies Linux/macOS; other platforms fail
closed rather than trusting a context's type or load-time caller.
No replacement worker-yield API is added. Main-thread key aliasing remains
separate work in #162.

## Native canonical slot names

`RuntimeContext::canonical_key_for_slot` safely copies the running server's
canonical slot name into an owned `String` (#146). Registration, client, event
and locked worker views share the API. Invalid slots return `None` before
native access. Valid slots return errors for an unavailable API (Redis before
7.4), an unexpected null name or invalid UTF-8, at every compatibility floor.
No native pointer escapes and no braces or prefix are added. Native names
follow Redis's table without a new cross-version stability promise.

There is no automatic fallback to `cluster::key_for_slot`, whose exact stable
names and compatibility fixture are unchanged. Substituting that helper for
native names can rename persisted keys. The concrete downstream consumer in
#89 keeps its own explicit Redis 7.2 fallback; this change does not modify it.
The example and native tests exercise exact bytes, every slot, older servers,
missing bindings, context views and worker teardown. Upstream has no safe
wrapper for this native API.

## Context-bound random fills

`RuntimeContext::fill_random_bytes` and `fill_random_hex` wrap Redis's native
random generator with caller-owned mutable slices (#144). They are shared by
registration, client, event and locked worker views. Redis documents the
generator as not thread safe, so the runtime view supplies initialization and
lock guarantees. The methods fill exactly the supplied slice, without an output
allocation, and return a missing-binding error before mutation at every floor.
Empty buffers succeed after checking availability; hex output consists of
lowercase ASCII characters, including odd lengths, with no NUL terminator.
The downstream port's per-load generation ID can use `fill_random_hex` in place
of raw FFI. Native tests cover bounds, context views, missing bindings and worker
teardown without probabilistic uniqueness assertions.

The design decisions in #51 and #60 preserve owned Rust shared storage and
`CONFIG GET` through `call`; no retained-native storage or configuration-read
API is added.

## Native API availability

`RuntimeContext::api_available(&str)` queries Redis's native API registry for a
case-sensitive short name, such as `AddPostNotificationJob` (#117). Registration,
client, event and locked worker views share it. The context preserves initialized,
locked access; the query returns presence, not permission or capability. Unknown
names return false, interior NUL is an error, and the result is independent of
the compile-time compatibility floor and cached raw bindings. Upstream has no
safe context-bound query.

`EventContext::add_post_notification_job` checks its binding before transferring
callback ownership. A missing API returns `Status::Err` at 7.2+ floors instead of
panicking; older floors retain their API error. Existing signatures stay intact
and every refused path releases captures. Native tests hide the lookup and job
bindings under the Redis lock to verify errors, cleanup and recovery at both
floors. The `keyspace_to_stream` example checks availability safely during load.

## Post-notification job lifetime

The SDK retains lifecycle accounting for every job accepted by
`add_post_notification_job` until Redis frees its callback data (#139).
Generated module unload refuses before user deinit while jobs remain,
including when application work was cancelled or the callback panicked.
Submission during generated load/unload returns `Status::Err` and drops
captures immediately. Failed loads and retained-image reloads cannot inherit
queued callbacks. Signatures and compatibility floors are unchanged; upstream
does not protect these jobs in its generated unload. Native tests exercise
queued and executing jobs, cancellation, callback/destructor panics, native
submission refusal and load/unload recovery.

## Runtime server-event subscriptions

`EventContext::subscribe_to_server_event` accepts a typed `ServerEventHandler`
with a static function (#114). One SDK adapter per native event fans out to
attribute handlers, then runtime handlers in registration order. Repeated
function addresses are idempotent, including functions registered by attributes.
Each callback contains panics independently and snapshots handlers before user
code so reentrant registration is safe. Failed native subscription stores
nothing. The `redis_module!` lifecycle clears the registry after failed loads
and successful unloads, while rejected unloads preserve it. Captured closures
and unsubscribe tokens are outside this API. Upstream offers attribute handlers
only. The runtime example and integration tests cover conditional registration,
fan-out, reentrant addition, panics and retained-image load/unload recovery.

## Redis OSS 8.x header declarations

`src/include/redismodule.h` is upstream's header at `a383429` plus what Redis
OSS 8.10.2's `src/redismodule.h` declares and upstream's lacks, in OSS's text
and at OSS's positions, so a later refresh from either header stays a small
diff (#106). The committed bindings include the additions; the SDK adds no
wrappers for them (#90). Each API gets its `REDISMODULE_GET_API` line in
`RedisModule_InitAPI`, so a server without it leaves the `raw` pointer `None`
and the module still loads, and no compatibility floor changes. The first
release is the first examined `module.c` that registers the API or uses the
name:

- 8.8.3, absent from 8.6.7: `SubscribeToKeyspaceEventsWithSubkeys`,
  `UnsubscribeFromKeyspaceEventsWithSubkeys` and
  `NotifyKeyspaceEventWithSubkeys`, with the callback type
  `RedisModuleNotificationWithSubkeysFunc`; `REDISMODULE_KEYTYPE_ARRAY`; and
  the delivery flags `REDISMODULE_NOTIFY_FLAG_NONE` and
  `REDISMODULE_NOTIFY_FLAG_SUBKEYS_REQUIRED`.
- 8.10.2, absent from 8.8.3: `AddPostNotificationJobForKey`, with
  `RedisModulePostNotifyJobPerKeyFunc`; `GetClusterNodeSlotRanges`;
  `RedisModulePostNotifyJobFunc`; the cluster topology change event
  (`REDISMODULE_EVENT_CLUSTER_TOPOLOGY_CHANGE`,
  `RedisModuleEvent_ClusterTopologyChange`,
  `RedisModuleClusterTopologyChangeInfo`,
  `REDISMODULE_CLUSTER_TOPOLOGY_CHANGE_INFO_VERSION` and the four
  `REDISMODULE_CLUSTER_TOPOLOGY_CHANGE_FLAG_*` reasons); and
  `REDISMODULE_SUBEVENT_CLUSTER_SLOT_MIGRATION_MIGRATE_MODULE_PROPAGATE_END`.
- Not checked: `REDISMODULE_NOTIFY_ARRAY` and the four
  `REDISMODULE_NOTIFY_SUBKEY*` flags. No examined `module.c` uses those
  names; 8.8.3's is the first to use the server's own subkey flags.

The `_NEXT` sentinels for notification flags, events and slot migration
sub-events take OSS's values, and the topology change event's is added.
They have no binding: `build.rs` allowlists variables matching
`(REDIS|Redis).*`, which a name starting with an underscore cannot match.

`RedisModule_GetUserUsername` now takes the context first, as `module.c` of
Redis 8.8.3 and 8.10.2 defines it and OSS's header declares it. Upstream's
header declares it with only the user, from the same unstable snapshot, so a
call through upstream's binding passes the user where Redis reads the context
and reads the user from an unset argument. The SDK does not call it. No
upstream issue or pull request reports it.

The header still differs from OSS 8.10.2's:

- It keeps upstream's Redis Enterprise declarations: the `Big*` entries,
  `IsKeyInRam`, `SetOpenFilesReservation`, `SwapPrefetchKey` and its flags,
  `REDISMODULE_OPTIONS_REQUIRE_LOADED_KEYS_IN_RAM` and
  `REDISMODULE_NOTIFY_TRIMMED`.
- It includes upstream's persistence-event payload
  `RedisModulePersistenceInfoV1` and its `RedisModulePersistenceInfo` alias,
  `REDISMODULE_PERSISTENCEINFO_VERSION` and
  `REDISMODULE_PERSISTENCE_FLAG_SYNCER` from [upstream PR 490][p490], plus
  `REDISMODULE_PERSISTENCE_FLAG_STDRDB` (`1<<1`) and its standard-RDB save
  comment from [upstream PR 491][p491] (#150). OSS 8.10.2's header has none of
  these declarations. They add no API pointers or compatibility-floor changes;
  the new flag leaves the existing payload layout and syncer value unchanged.
- Value 8 has two key type names: upstream's `REDISMODULE_KEYTYPE_GCRA`, from
  a Redis unstable snapshot, and OSS's `REDISMODULE_KEYTYPE_ARRAY`. OSS
  returns a GCRA type only when built with `ENABLE_GCRA`. `KeyType::Array`
  now uses `REDISMODULE_KEYTYPE_ARRAY` instead of a constant of its own.
- `REDISMODULE_NOTIFY_RATE_LIMIT` keeps upstream's `1<<18`. OSS defines it as
  `1<<24`, only with `ENABLE_GCRA`, and leaves bit 18 unused; the header takes
  neither that nor the `ENABLE_GCRA` value of `_REDISMODULE_NOTIFY_NEXT`.
- `REDISMODULE_NOTIFY_ALL` keeps upstream's value. OSS adds
  `REDISMODULE_NOTIFY_ARRAY` to it; taking that would add array events to
  `NotifyEvent::ALL`, and before Redis 8.8 every subscription with it would
  log the bit as unsupported.
- `RedisModulePostNotificationJobFunc` stays upstream's typedef, which
  `AddPostNotificationJob` still names; OSS makes it an alias of
  `RedisModulePostNotifyJobFunc`, the same function type.
- The five long-double declarations stay commented out, and
  `RedisModule_InitAPI` stays separate from `RedisModule_Init`, as upstream
  has them.

## Defrag registration warnings

Registration logs a warning only for defrag code the server cannot run: a
`#[defrag_function]` before Redis 6.2, which added
`RedisModule_RegisterDefragFunc`, and a `#[defrag_start_function]` or
`#[defrag_end_function]` before Redis 8.0, which added
`RedisModule_RegisterDefragCallbacks`. Upstream checks each API before it checks
whether the module registered any such code, so every module logs "Skip register
defrag function" on Redis 6.0 and "Skip register defrag callbacks" on Redis 6.2
to 7.4, which have no `RedisModule_RegisterDefragCallbacks`. On Redis 6.0 it
also returns after the first warning, so a module with start or end functions
gets no warning about them. The #89 port of redis-event-stream-module, which has no defrag code,
logged the callbacks warning on Redis 7.2.16 and Redis Stack 7.4.7. An
integration test checks the server log for a module with no defrag code and one
with all three kinds; before the change it failed on Redis 6.0.20 and 7.2.16. No
upstream issue or pull request reports it.

## Redis 6 replies

`RedisValue::Bool`, `RedisValue::BigNumber` and `RedisValue::VerbatimString`
replies and `Context::get_current_user` use module APIs that Redis 7.0 added.
Upstream unwraps them, so they panic on Redis 6; in the fork the panic guard
turned that into `ERR command panicked`, and a bool inside an array or a set
left the client waiting for the rest of the reply. They now reply the way
Redis 7 replies to a RESP2 client: a bool is the integer 1 or 0 and a big
number a bulk string. Verbatim text keeps its type in the `txt` format, which
Redis 6 can send, and is a bulk string in any other format. `get_current_user`
reads the name with `RedisModule_GetClientUserNameById` on Redis 6.2 and
returns `None` on Redis 6.0.

A set reply on Redis 6, which has no `RedisModule_ReplyWithSet`, is an array.
Upstream, like the fork before this change, announced twice as many elements as
it sent, so the client waited for elements that never came.

An integration test that runs in the Redis 6.0.20 CI job checks each reply over
RESP2 and RESP3. No upstream issue or pull request reports these problems;
[upstream issue 378][i378] and [upstream issue 404][i404] ask for tests and CI
on Redis 6 in general.

## Array key type

`KeyType` maps value 8 to `KeyType::Array`. Redis 8.8 and later return 8 from
`RM_KeyType` for array keys, the type `ARSET` creates, and declare it as
`REDISMODULE_KEYTYPE_ARRAY`; GCRA is compiled only with `ENABLE_GCRA`.
Upstream's header names 8 only `REDISMODULE_KEYTYPE_GCRA`, from a Redis
unstable snapshot; the fork's header also declares `REDISMODULE_KEYTYPE_ARRAY`,
as the Redis OSS 8.x header declarations section above describes. Upstream's
`KeyType` has no variant for 8, and its `From<c_int>` unwraps `from_i32`, so
`key_type` on an array key panics there. Before this change the fork reported
such keys as a `KeyType::Gcra` it had added. An integration test checks every
built-in key type the server has, arrays included where the server provides
`ARSET`; on Redis 8.10.2 it reported `Gcra` for an array key before the change.
No upstream issue or pull request reports it.

## Call replies are not Send

`CallReply` and `ErrorCallReply`, and through them `ErrorReply` and
`CallResult`, are no longer `Send`. Upstream PR 349, which added the cron server
event, added both impls without a use or a soundness argument, and nothing in
the SDK, its examples or the wasm host uses them. Freeing a reply reads the
context that made it in `autoMemoryFreed`: on Redis 6.0 to 7.0 every reply
carries it, and on 7.2 and later error replies created before the command runs
and replies under AutoMemory do. On 6.0 and 6.2, `RM_Replicate` and `RM_Call`
with `!` write the field it reads on the owning thread, so safe code that
dropped a reply in a scoped thread while its command replicated raced on it.
With ThreadSanitizer Redis 6.0.20 a probe reported a data race between
`moduleReplicateMultiIfNeeded` and `autoMemoryFreed`, and a control that dropped
the reply on the owning thread reported none. From 7.0 only AutoMemory writes
the field, and `auto_memory` is already unsafe. Compile-fail controls reject
moving each type to another thread. Upstream has the same impls; no upstream
issue or pull request reports the race.

## Detached context across reload

`redis_module!` frees and clears `MODULE_CONTEXT` when an unload commits or a
load fails, and stores a fresh detached context on every load. Previously the
macro ignored `set_context` refusing a second context, so when the module's
image stayed mapped a reload kept the first load's context, whose `RedisModule`
`moduleUnload` had freed. On AddressSanitizer Redis 8.10.2 a detached worker's
`RM_Call` after a reload was a heap-use-after-free. The SDK logger kept the same
stale context, because `log::set_logger` succeeds once per process;
`logging::setup()` now adopts the current context when the SDK logger is
already installed, and the logger leaves a context the SDK frees.
`DetachedContext::lock` re-checks the context after taking the lock, which Redis
takes without reading the context, and panics if an unload released it
meanwhile. Event loop callbacks that Redis runs while no context is stored are
skipped. A native regression unloads and reloads three times and fails one
load, with the logger and a detached worker, and checks that the image stayed
mapped; without the unload release it reports a replaced stale context, and
without the logger change the reload fails. Upstream has the same code; no
upstream issue or pull request reports it.

## Unload with pending blocking calls

The `redis_module!` unload hook now refuses `MODULE UNLOAD` while an unblock
handler installed with `set_unblock_handler` has neither run nor been
aborted. Redis does not count an async `RM_Call`'s temporary client in
`module->blocked_clients`, so it accepted the unload, then
`moduleCallCommandUnblockedHandler` read the freed module struct and called the
handler when the call unblocked: a heap-use-after-free under AddressSanitizer
on Redis 8.10.2. The SDK counts installed handlers, releasing each after its
callback or a successful abort, and checks the count before user deinit.
Blocking calls fail while the module loads or unloads: Redis frees a failed
load without calling the unload hook, and asserts that the forced unload after
a rejected `MODULE LOADEX` configuration succeeds. Native regressions refuse
an unload with a pending, panicking or worker-installed handler and allow it
once the handler runs, after an abort, after a failed abort, with no handler and
after a reload; `init` and deinit blocking calls are refused, and the forced
unload after a rejected `LOADEX` succeeds.
Upstream has the same blocking-call code, from upstream PR 333; no upstream
issue or pull request reports it.

## Call reply context lifetimes

`call_ext` and immediately resolved `call_blocking` replies now borrow their
context; previously they were `CallResult<'static>`. Values returned from
`with_call_user` and `with_db` closures may borrow the view, which only widens
what compiles. Redis 6.0 to 7.0 store the calling context in every reply and
read it in `RM_FreeCallReply`; 7.2 and later store it in error replies created
before the command runs and, under AutoMemory, in every reply, which AutoMemory
also frees when the callback returns. With AddressSanitizer, a reply kept past
a command was a stack-use-after-return on 7.0.15, as was a kept pre-execution
error reply on 8.10.2, and a reply kept past a worker guard on 7.0.15 was a
heap-use-after-free. With AutoMemory, a kept reply crashed release builds of
7.0.15 and 8.10.2 when dropped.
`RuntimeContext::auto_memory` is now `unsafe`, because AutoMemory also frees a
blocking call's promise reply and a `FutureHandler` kept past its callback
crashed Redis 8.10.2 in `abort_and_dispose`. Compile-fail controls reject the
escapes and a safe AutoMemory call; native regressions copy reply bytes in
command and worker contexts with AutoMemory off and on, and dispose a blocking
call's handle before an AutoMemory callback returns. Upstream has the same
signatures; upstream PR 233 noted that AutoMemory may not work with the SDK's
RAII ownership, and no upstream issue or pull request addresses call replies.

## Blocking-call unblock handlers

`FutureCallReply::set_unblock_handler` requires `Send + 'static` handlers.
Redis keeps the boxed handler on the promise until the command unblocks or is
aborted, and `FutureHandler::dispose` releases only the promise reply's
reference, so a handler borrowing locals could run after their scope ended.
A handler installed from a module-owned worker ran on the main thread without
a `Send` bound. `abort_and_dispose` released an aborted handler with
`std::alloc::dealloc`, which for a zero-sized handler freed a dangling pointer
and aborted the server; it now uses `Box::from_raw`. Compile-fail controls
cover dispose, abort, `mem::forget` and a non-`Send` capture. Native
regressions abort empty and capturing handlers, checking that neither runs and
each capture drops once, and abort a kept handle after its handler ran.
`FutureHandler` is now exported, so a kept handle can be named. Upstream has
the same code, from upstream PR 333; no upstream issue or pull request reports
it. Unloading a module with a pending blocking call and replies kept past
AutoMemory collection are separate.

## Stream trim results

`RedisKeyWritable::trim_stream_by_id` accepts zero as a successful deletion
count; only a negative native result is an error. Exact and approximate native
regressions compare deletion counts and retained entries with `XTRIM MINID`,
including no-op and empty-stream trims. Missing keys and wrong types still
return errors; API availability and the public method signature are unchanged.

## Open key context lifetimes

Safe key opens now return `RedisKey<'ctx>` and `RedisKeyWritable<'ctx>` tied to
`RuntimeContext`; an owning `ScanKeyCursor<'ctx>` preserves that borrow. Native
key close uses the opening context even without AutoMemory, so previously a
worker could unlock and free that context before dropping its key. Compiler
regressions reject guard escape and early unlock across all four open methods,
DMA/stream views and owning key scans. Native worker coverage exercises reads,
writes, binary DMA data and scanning with AutoMemory disabled and enabled.
Unsafe raw constructors retain their context, lifetime and lock obligations;
no general native-handle storage API is introduced.

## Server INFO snapshot lifetime

`RuntimeContext::server_info` returns a snapshot tied to its runtime borrow.
Previously safe code could keep the snapshot after a worker guard unlocked
and freed its native context; snapshot cleanup then used that stale context.
Compile controls now reject both scope escape and early guard drop. Native
tests cover valid worker use with AutoMemory off and on, and copying fields
into owned Rust values before unlocking. General native-handle storage is separate.

## INFO handler state access

The [INFO handler guide](docs/INFO-HANDLERS.md) traces ordinary, nested and crash
callbacks across tagged Redis releases. `InfoContext` remains an output-only
view without a Redis lock proof or runtime operations. Compile-fail controls
preserve that boundary; a native-tested atomic snapshot example supports
ordinary INFO while skipping custom output for crash reports. This does not
promise an async-signal-safe SDK crash-report path or introduce a new capability.

## Compatibility-floor workspace controls

A [workspace guide](docs/COMPATIBILITY-FLOORS.md) and isolated compile fixture
exercise two module consumers using the same SDK. They verify separate and
aligned floor selections. The SDK build script now rejects conflicting defaults,
combined floors and missing floors before C compilation or wrapper expansion. CI runs the controls on the pinned toolchain
and MSRV. This documents the current contract without changing defaults or native
availability checks; feature redesign is separate.

## Macro implementation dependencies

Both macro crates use Syn 2. The public crate replaces `serde_syn` with a private
parser for the existing metadata grammar; command and reply generation retain
their existing names and behavior. Compatibility tests cover typed and quoted
metadata, options, recursive command help, key specs and integer rules. Invalid
metadata still fails compilation; diagnostic wording may differ.

## Base

- This fork branches from upstream master at [a808377] (2026-09-27, the merge of
  [upstream PR 486][p486]).
- Upstream commits since then that this fork does not have:
  - [cca5360](https://github.com/RedisLabsModules/redismodule-rs/commit/cca5360)
    (2026-10-16, [upstream PR 488][p488]): fixes `ServerInfo::field` leaking its
    string. This fork has the same fix in [813cfa0], and `field` returns `None`
    for a field name containing a NUL byte, as upstream's does, since
    [9ea85f4].
  - [4ab88e7](https://github.com/RedisLabsModules/redismodule-rs/commit/4ab88e7)
    (2026-10-20, [upstream PR 489][p489]): adds
    `REDISMODULE_OPTIONS_REQUIRE_LOADED_KEYS_IN_RAM` to `redismodule.h`. This
    fork's header and committed bindings include the define, and
    `ModuleOptions::REQUIRE_LOADED_KEYS_IN_RAM` exposes
    it. Redis OSS 6.0 to 8.10 stores the option and ignores it.
  - [1c84d3d](https://github.com/RedisLabsModules/redismodule-rs/commit/1c84d3d2f4597421f196f1110f80bfe48be178c9)
    (2026-10-26, [upstream PR 490][p490]): adds the persistence-event payload
    and syncer flag. Included in the header and committed bindings; see the
    header differences above. The upstream review checked all 42 open pull
    requests on 2026-10-29; none had been updated since the previous review
    at 2026-10-22T20:45:00Z. The older pull request assessment stays in #101.
  - [a383429](https://github.com/RedisLabsModules/redismodule-rs/commit/a383429360733936751bed5758648b01e48e7e55)
    (2026-11-01, [upstream PR 491][p491]): adds
    `REDISMODULE_PERSISTENCE_FLAG_STDRDB` (`1<<1`) and its comment for standard
    RDB saves restored one key at a time. Included in the header and committed
    bindings by #150, alongside the persistence-event payload, version and syncer
    flag. This additive declaration changes no API pointer, struct layout,
    dispatch or compatibility floor.
  - [019f2a0](https://github.com/RedisLabsModules/redismodule-rs/commit/019f2a0bb240cab7fd41f8735f242202225e0d9c)
    (2026-11-22, [upstream PR 492][p492]): rejects numeric configuration defaults
    outside their declared inclusive bounds at module load. Already covered by
    [5bf61ff]: `register_i64_configuration` checks the resolved default before
    native registration, and `redis_module!` propagates its error. This also
    covers manual registration and memory defaults after unit conversion.
    Existing integration tests cover numeric boundaries and out-of-range module
    arguments, memory-unit bounds and `MODULE LOADEX` precedence.
- The #148 review checked upstream master at `a383429` and all 42 open pull
  requests on 2026-11-02 at 16:19:39 UTC. No open pull request had been updated
  since the recorded cutoff of 2026-10-30T03:42:01Z. The earlier pull request
  assessments remain unchanged. That review identified only the standard-RDB
  constant for a new port; #150 now includes its declaration and binding.
- The #259 review checked upstream master at `019f2a0` and all 42 open pull
  requests on 2026-11-23 at 18:42:16 UTC. No open pull request had been updated
  since the recorded cutoff of 2026-11-02T16:19:39Z. The earlier pull request
  assessments remain unchanged; no new port is needed.

## Upstream issues this fork fixes

"Partly" means the change covers part of what the issue asks; the note says
what is left.

| upstream issue | title | change | status |
|---|---|---|---|
| [7][i7] | Parameters shouldn't be owned by command | `ArgCursor` parses arguments by borrowing them ([ce0c36d]). Commands still receive `Vec<RedisString>`. | partly |
| [89][i89] | `cargo test` panics on crates with dependency on `redis_module` | The `system-allocator-fallback` feature lets a module's tests allocate outside Redis ([a6841fb]). | fixed |
| [134][i134] | Support for non-utf8/binary-safe data | `RedisString::create` keeps NUL bytes ([7333dba]); call replies holding NUL, CR or LF stay bulk strings instead of becoming simple strings ([b29cd45]); hash fields can be any bytes ([dd25376]). `RedisKeyWritable::write` still takes `&str`. | partly |
| [150][i150] | Issues building examples modules | A default build uses committed bindings and needs no bindgen or libclang ([c1dc312]). It still compiles a C stub with `cc`. | partly |
| [205][i205] | Functions suppressing not_unsafe_ptr_arg_deref clippy lint are unsound | Functions that take raw pointers are `unsafe` or private; no `not_unsafe_ptr_arg_deref` allows remain ([ce0c36d], [813cfa0], [24cd5ff], [3de40d8]). | fixed |
| [234][i234] | Incorrect Return Type from `Context::call()` | Call replies keep simple versus bulk strings ([b29cd45], [41238c3]). | fixed |
| [246][i246] | How to use binary/bytes/stringbuffer type | Hash fields and values as bytes ([dd25376]). `RedisKeyWritable::write` still takes `&str`; `as_string_dma` writes bytes. | partly |
| [251][i251] | key.delete always returns okay - whether or not the key exists | `delete` and `unlink` return whether a value was removed ([0196506]). | fixed |
| [287][i287] | Replace `unwrap` with `expect` and proper error message | Module API calls go through macros that name a missing API instead of unwrapping `None`; no `RedisModule_X.unwrap()` calls remain ([68b33ab]). | fixed |
| [332][i332] | Consider changing command flags in bitflags | `redis_module!` checks command flags at compile time ([1c57c65]). They are still a string. | partly |
| [351][i351] | Separate detached and thread safe context to be a different context | `Context` can no longer be built from any pointer by safe code, and `RedisGILGuard` can no longer hand out two mutable references ([24cd5ff]). Command, registration, event, and worker views now separate client and module capabilities through a shared runtime view. Worker guards borrow their owner; native resource lifetimes remain separate work. | partly |
| [358][i358] | Refactor RedisString API | String views borrow from their owner, and strings no longer keep or free through the context they were created with ([ce0c36d], [813cfa0]). | fixed |
| [365][i365] | Redis requires the length of native type names to be exactly 9 characters? | A type name or encoding version Redis would reject fails to compile ([2444ae1]). | fixed |
| [416][i416] | Work around rust-analzyer | Doc comments inside the `redis_module!` matcher are plain comments ([113216b]). | fixed |
| [473][i473] | Logging panics across the FFI boundary on messages containing interior NUL bytes | Log messages go through a fixed `%s` format, with NUL written as `\0` ([3700a31]). | fixed |

Related: [upstream issue 471][i471] (Unsound usages of unsafe implementation
about c_void) is about enum configuration registration. This fork does not change
the `c_void` use the issue describes; configuration registration now returns
Redis's errors and frees the private data Redis rejects ([c3432c5]).

## Upstream pull requests this fork includes, adapts or supersedes

The one-time assessment in #101 covers the 26 previously unlisted pull
requests below, including proposals deferred rather than ported. Their current
diffs and the 42 open upstream pull requests were checked on 2026-10-30 against
upstream master `1c84d3d` and this fork's SDK at `d710daf`. No open upstream
pull request had changed since the preceding watch review. Missing wrappers
stay ranked in [the API inventory](docs/API-COVERAGE.md#ranking-by-evidence-of-need):
that inventory requires a concrete consumer this repository can build and test
before creating implementation work. This assessment selects no additional
ports; the existing runtime subscription and streaming reply questions remain
in #114 and #55.

| upstream PR | title | state upstream | in this fork |
|---|---|---|---|
| [93][p93] | Changed parse_call_reply to return a BulkString. | open | Adapted: string call replies keep their type ([b29cd45], [41238c3]). |
| [247][p247] | adds bytes-accepting versions of key methods | open | The hash part, as `hash_set_by_string` and `hash_del_by_string` ([dd25376]). |
| [269][p269], [277][p277] | clean some code warnings; revert get-value lifetime changes | closed; both merged | 269 tied the reference `RedisKeyWritable::get_value` returns to the key; 277 reverted that so a caller could keep the reference next to the key. This fork ties it to the key again, through `&mut self` ([72eaf1a]); see the breaking changes. |
| [368][p368] | fix: version_from_info from info cmd && change test start_redis_server_with_module add module args | open | The empty-capture panic is fixed ([b29cd45]) and the parser no longer uses a regex ([86b8113]). |
| [375][p375] | Update dependencies and refactor the FFI calls | open | Covered differently: module API calls go through lookup macros that name a missing API ([68b33ab]), and dependencies were removed or updated ([86b8113], [0e1d8f2]). |
| [386][p386] | Derive hash and comparison traits for RedisAlloc | open | Ported ([b0135e0]). |
| [397][p397] | Add API to get dbsize | open | Ported ([b0135e0]). |
| [417][p417] | README: update Redis Modules API link | open | Included, with the other redirected links ([113216b]). |
| [420][p420] | Breaking Change Proposal: Replace `isize` with `i32` or `u32` as representations for enums. | open | Done as `#[repr(i32)]`, with non-panicking conversions ([5dbf237]). |
| [427][p427] | Replace doc /// comment into regular comment // inside macro. | open | Included ([113216b]). |
| [467][p467] | implement std::error::Error for RedisError and cleanup | open | Reworked: `RedisError` implements `Error`, with explicit `From` conversions ([eaaf9b2]). |
| [476][p476] | fix: make logging total on messages with interior NUL bytes | closed | Adapted, and the message no longer passes as a format string ([3700a31]). |
| [477][p477] | Add example and support for shutdown server event | open | Ported ([b0135e0]). |
| [483][p483] | [MOD-17680] Honour layouts requiring more than 16-byte alignment | open | The same bug is fixed here ([e81393d]). |
| [487][p487], [488][p488] | Fix ServerInfo::field leak with a null context.; Fix ServerInfo field string leaks with and without auto-memory | closed; 488 merged | The same fix ([813cfa0]), and 488's `None` for a field name with a NUL byte ([9ea85f4]); see Base. |
| [489][p489] | Add `REDISMODULE_OPTIONS_REQUIRE_LOADED_KEYS_IN_RAM` to redismodule.h | closed; merged | Included in the header and bindings, and exposed as `ModuleOptions::REQUIRE_LOADED_KEYS_IN_RAM`; see Base. |
| [490][p490] | update redismodule.h with RedisModulePersistenceInfo | closed; merged | Included in the header and bindings: the persistence-event payload, version and syncer flag; see Base. |
| [491][p491] | add `REDISMODULE_PERSISTENCE_FLAG_STDRDB` to `redismodule.h` | closed; merged | Included in the header and bindings by #150: the standard-RDB persistence flag and comment; payload layout and existing flags stay unchanged. |
| [100][p100] | Added hash_get macro to allow getting multiple hash fields at once | open | Superseded by `RedisKey::hash_get_multi` and `HMGetResult`, which handle retained values and missing fields without exposing native variadic calls in a caller's macro expansion. No additional port. |
| [168][p168] | add support for Command filter | open | Deferred with 437: no safe command-filter wrapper exists here. A port needs its own borrowed callback view and audited argument ownership, rather than public raw contexts. The API inventory ranks this gap third; no buildable downstream consumer is identified. |
| [169][p169] | initial commit of dictionary support | open draft | Deferred: no SDK dictionary wrapper. The draft's native value pointers and iterator lifetimes need an ownership design; Rust collections remain available. Keep the gap in the API inventory until a concrete module needs a native dictionary. |
| [193][p193] | codecov integration | open | Not adopted: adds a nightly coverage workflow, downloads a latest binary, uses `--all-features` despite mutually exclusive floors, and uploads to Codecov. The fork's pinned-toolchain server/floor matrix already exercises the SDK; no coverage service is part of the current workflow. |
| [228][p228] | add support for dictionary | open draft | Deferred with 169: this draft adds only creation and destruction around raw dictionary/context pointers, not usable map operations. No additional capability over the raw bindings justifies a port without a consumer. |
| [229][p229] | API extentions. | open | Mostly superseded: scans, streams, typed server-event attributes, call options, RESP3 values, role/OOM queries, scoped ACL-call users, configuration registration and allocator fallback exist here. Direct incremental reply construction remains the #55 design question; conditional runtime server-event subscription remains #114. Do not port the draft's broad context access or callback ownership wholesale. |
| [240][p240] | add ERR prefix to error | open | Not adopted: unconditionally adding `ERR` in `Display` would duplicate existing prefixes and change explicit codes such as `WRONGTYPE`. This fork preserves explicit error text, and standard-error conversions and `RedisError::from_error` add `ERR` at conversion time. |
| [245][p245] | Publicizing RedisKey member | open | Superseded by `to_raw_parts`, which consumes the key and transfers native close responsibility, and unsafe `from_raw_parts`. `key_inner` stays private to protect the key/context lifetime. Its unrelated CircleCI/readies changes do not fit this fork's CI. |
| [325][p325] | Publishing test, both on PR and manually available | open | Not adopted: the fork distributes git pre-release tags and requires separate owner authorization for publication. Upstream-only release workflows remain disabled here; a fake-version publishing workflow would not validate the supported git installation path. |
| [336][p336] | Add checks for module initialisation. | open | Not adopted as written: `RedisModule_OnLoad` is unsafe and requires valid Redis callback inputs. The fork's unsafe `decode_args` already handles zero/negative counts and null argv without constructing a slice. Dereferencing `*argv` before checking the count and logging before API initialization, as this PR does, are unsuitable guards. |
| [354][p354] | Add capability to create module users | open | Deferred: scoped calls and ACL checks for existing users are supported, but owned module-user creation, ACL mutation and client authentication are not. A port needs callback/unload and user-lifetime rules; the draft's unconditional `Send` is unsuitable. Keep the distinct gap ranked in the API inventory pending a concrete consumer. |
| [374][p374] | CI improvements | open | Not adopted: the fork already runs formatting, Clippy, dependency-policy checks and tests in GitHub Actions on its pinned toolchain. CircleCI/Makefile changes and additional nightly, pants and spelling workflows do not replace or extend the required validation for this work. |
| [391][p391] | Add API to get expire for RedisKey | open | Deferred: raw `GetExpire` and `GetAbsExpire` are declared but have no key wrapper. A future key API should handle absent keys, no-expiry sentinels and API availability rather than copy the draft's unchecked pointer lookup. Ranked in the API inventory; no concrete consumer identified. |
| [400][p400] | Update the headers to the latest state. | open | OSS additions are covered by the current header, except the deliberately disabled long-double APIs described above. Enterprise sharding, swap metadata and type extensions, plus the separate RLEC header/build mode, are not adopted without an Enterprise consumer. Keep `init_api` and the separate initialization entry point used by this fork. |
| [405][p405] | Avoid calling decode args if there are no args given when loading module | open draft | Covered: `decode_args` returns early for null argv or a nonpositive count. It is unsafe, explicitly documents the remaining pointer requirements, and retains each native string independently of the callback. |
| [431][p431] | MOD-11297: cleanup add crate owner | open | Already covered: the crate-owner invitation workflow is absent. No crates.io ownership changes are needed or authorized by the fork's development workflow. |
| [437][p437] | Add Rust bindings for Redis Module Command Filter APIs (upstream PR 3) | open | Deferred: all eight APIs remain raw. The proposed public raw-pointer constructors, argument ownership and unregister behavior need adaptation to a registration owner and borrowed filter callback view. Ranked with 168 in the API inventory, without a buildable downstream consumer. |
| [442][p442] | Add New missing events | open | Header constants `OVERWRITTEN` and `TYPE_CHANGED` are already present; `NotifyEvent` does not expose them. Defer the flag wrappers with the API inventory's request list until a concrete consumer appears. The command-filter code included in its diff is the separate 437 proposal. |
| [444][p444] | Add lru lfu api support | open | Deferred: `SetLRU`, `GetLRU`, `SetLFU` and `GetLFU` remain raw. A key wrapper needs checked statuses, null-key handling and duration conversion. The inventory ranks this fourth; the bundled filter/event changes are assessed under 437/442, not additional implementations. |
| [446][p446] | Add support for randomkey API | open | Deferred: raw `RandomKey` is available; there is no `RuntimeContext` wrapper. The inventory ranks this fifth; `RANDOMKEY` through `call` is the existing command path. A direct wrapper needs native-string ownership tests and a concrete consumer before porting. |
| [452][p452] | bring complete redismodule.h | open | Not a wholesale OSS header refresh: the diff defines `REDISMODULE_H_ENTERPRISE` and adds Enterprise/internal hooks, sharding, SST replication, auto-memory internals and call variants. Retain the OSS 8.10.2 refresh plus existing Enterprise declarations described above; defer the extra interfaces without a consumer. Do not remove `init_api` or replace deliberate typedef/signature differences. |
| [459][p459] | Add constant for accessing trimmed keys | open | Covered: `KeyFlags::ACCESS_TRIMMED` already exposes the header constant inherited from upstream PR 468. |
| [466][p466] | ci: Add a dry-run workflow for release PRs | open | Not adopted for this stage: registry publication is separately authorized, while current pre-releases validate a git dependency. A workspace publish dry run belongs with eventual crates.io release preparation, not every SDK manifest change. |
| [469][p469] | add RedisKey::name method | open | Deferred: raw `GetKeyNameFromModuleKey` exists, but `RedisKey::name` does not. A wrapper must retain the borrowed native name without first treating it as an owned string. The API inventory ranks this eighth; callers that open a key already have its name and no additional consumer is identified. |
| [482][p482] | feat: add try_scan/try_for_each to the scan cursors | open draft | Deferred: scans are safe here but lack callback-driven `ControlFlow` cancellation. The draft suppresses later callbacks in the current batch; it cannot stop Redis mid-batch, so resuming skips the unvisited entries in that batch. Adapt only for a consumer accepting those semantics, preserving this fork's mutable callback borrowing, optional set values and panic containment. |
| [484][p484] | MOD-18400: Expose WBM budget APIs in Rust | open draft | Deferred: the actual diff adds `SetWriteBufferBudget`, not the allocate/free pair named in the description. It extends the Enterprise budget interface and is absent from the fork and OSS 8.10.2. No tested consumer justifies adding a new header declaration or wrapper now. |
| [85][p85], [348][p348], [360][p360], [361][p361] | dependency updates | open | Superseded: `enum-primitive-derive` removed ([5dbf237]), `nix` and `strum_macros` removed ([86b8113]), bindgen at 0.73 ([0e1d8f2]). |

## Fixes with no upstream issue or pull request

When Redis lacks `AddACLCategory`, `redis_module!` logs one notice per load
and its registration context tracks the declared names for that load (#115).
Command builders and legacy definitions skip those custom names in optional
ACL categories, including commands registered by init. Built-in categories
remain available, required-category failures remain fatal, and unrelated
optional failures still warn. There is no global category cache or new public
registration API. The command-builder example and native regression cover
old/new servers, mixed categories, mandatory rejection and module reload.

Upstream's issues and pull requests, open and closed, were searched for each of
these in October 2026.

| change | problem |
|---|---|
| [b6371e9] | The `proc_macro_commands` example declared a key spec on a command with no keys; Redis 8.10 crashes on that spec. |
| [3700a31] | Log messages were passed to `RedisModule_Log` as the format string, so `%` in logged text was undefined behavior. (The NUL panic is upstream issue 473.) |
| [1d7aab1] | Modules using the registration attributes needed their own `linkme` dependency. |
| [e7d39ce] | `call_blocking` was compiled out under the 8.0 floor. |
| [813cfa0] | Strings freed themselves through the context they were created with, which may be gone; `ListPop` and the keys cursor leaked strings (the server info leak is upstream PRs 487 and 488); stream iterator strings were freed while Redis's automatic memory still held them. |
| [d2f790a] | String configuration getters leaked one string per `CONFIG GET`. |
| [c3432c5] | A rejected configuration registration was ignored and leaked its private data. |
| [c478791] | A panic in any callback unwound into Redis and aborted the server. |
| [a83e6d3] | Dropping a stream iterator deleted the current entry instead of stopping. |
| [762ab77] | A value rejected by `LoadConfigs` at load time was ignored; `init` ran with defaults and Redis then unloaded the module. |
| [7333dba] | Simple string replies with CR or LF ended early, and error replies turned non-ASCII text into invalid UTF-8. |
| [752b2a7] | Keys of the wrong type got a custom error instead of `WRONGTYPE`. |
| [d742fec] | Cron event handlers received 1 instead of the server's `hz`. |
| [332c68a] | `RedisKey::to_raw_parts` closed the key it handed over. |
| [e074cdb] | Verbatim call replies read their format through a null pointer. |
| [dd25376] | `hash_set` and `hash_del` reported replacing or deleting a field as an error. |
| [41238c3] | A failed call read as success (`CallReply::Unknown`), a dry run reported success on Redis before 7.2, and `reply_with_call_reply` left a RESP2 client waiting. |
| [3cb2121] | The ACL key check and unknown-user errors had no error code. |
| [2444ae1] | `RedisType` kept its registered type in a public `RefCell` while being `Sync`. |
| [5dbf237] | Converting an unlisted key type, reply type or status from `c_int` panicked. |
| [3de40d8] | `logging::setup_for_context` replaced the logger's context even when it failed, and `DefragContext::defrag_alloc` passed a zero-size layout to the allocator. |
| [86b8113] | Version parsing panicked on a number that overflows. |
| [955e3d4] | Under a floor below 7.2, a module whose commands come from `#[command]` did not load on Redis 7.0: registration required `RedisModule_SetCommandACLCategories`, which Redis 7.2 added (and which registration has used since [upstream PR 432][p432]), even for commands without ACL categories. Under the 7.0 floor, a command that failed to register was also ignored. |
| [dabad65] | The `configurations` block of `redis_module!` compiled only with all four groups and `module_args_as_configuration` listed, and a memory configuration given as a module argument with a unit, such as `8mb`, failed the load. |
| [9ea85f4] | `Context::server_info` panicked on a section name with a NUL byte (upstream still does); see the 488 row for `field`. |

## Additions

`ThreadSafeContext::try_lock` and `DetachedContext::try_lock` wrap
`RedisModule_ThreadSafeContextTryLock`, returning the same borrowed guards as
`lock` or `None` when the native lock attempt fails (#113). Guards keep the
existing call-user cleanup and unlock behavior; the detached path also checks
that unload or reload did not replace its context before acquisition. This
lets a worker check its stop flag rather than block on the Redis lock while
module unload joins it. The API exists in Redis 6.0.20 and every supported
floor. `examples/try_lock.rs` and the integration test cover contention,
repeated successful acquisition, explicit stop, unload and reload; the oldest
server CI job runs that test too.

`redis_module!` owns accepted configuration private data per load, releasing
observer captures and the final cached string getter reply after caught load
failures or successful deinit. Refused or panicking deinit retains this data;
caller-owned static storage is never destroyed. Callback access closes before
cleanup, and captured destructor panics are isolated after teardown commits.
Native configuration frames block unload until deferred completion. A
main-thread timer provides a fallback when a regular post-notification job is
unavailable or rejected; a worker in that situation conservatively blocks
unload for its load generation. Custom loaders retain the previous accepted
allocation behavior. This does not add general native-handle storage or change
public `RedisString` thread bounds. See the
[configuration lifecycle notes](docs/CONFIGURATION.md#registration-ownership-and-unload).

Timers use opaque `TimerHandle<T>` values with explicit cancellation and
metadata-only queries. **Breaking:** creation returns a result and requires
`Send + 'static` callbacks and payloads; untyped `stop_timer<T>` and
payload-borrowing `get_timer_info<T>` are replaced by `cancel_timer(&handle)`
and `timer_remaining(&handle)`. Cancellation recovers the payload at most once
and releases captured callback state. Dropping a handle leaves the timer
scheduled. Creation requires an active module bound through `redis_module!`
and fails during initialization or unload. SDK lifecycle hooks guard unload
against pending, firing or newly registered timers. See the
[migration guide](docs/MIGRATING-3.0.md#timers-use-typed-handles) and
[timer example](examples/timer.rs). Cancellation-on-drop and payload inspection
are separate work.

Repeated `CallOptionsBuilder::resp` selections now use the last requested
protocol. Previously, RESP2 did not clear earlier selections and a stale RESP3
flag overrode Auto. Other call flags and API signatures remain unchanged; the
same behavior applies when building blocking options. Native regression tests
check array/map reply kinds under both RESP2 and RESP3 clients.

Direct client blocking now validates the invocation before calling Redis.
Scripts, transactions, denied module calls and reply/timeout callback reentry
return an error rather than exposing an unusable handle or reaching native
assertions. **Breaking:** `Context::block_client()` returns a result; add `?`
before starting a worker. The reply-callback helper shares the checks, including
a fallback for Redis 6.0's older flags. See the
[migration guide](docs/MIGRATING-3.0.md#direct-client-blocking-returns-a-result)
and [blocked-client example](examples/block.rs).

Shared `RedisGILGuard<T>` storage now requires `T: Send`, closing access to
non-`Send` aliases outside Redis's lock. Owned non-`Sync` values remain
supported. String configurations can use `RedisGILGuard<Vec<u8>>` or
`Mutex<Vec<u8>>` for binary values, converting native strings only within
configuration callbacks. **Breaking:** shared native-string guards must migrate
to owned text/bytes or a separately audited retention design. `RedisString`
remains non-`Send` and non-`Sync`. The private call-user registry is thread-local;
native ownership fixtures retain their handles on the command thread. See the
[migration guide](docs/MIGRATING-3.0.md#shared-redis-guards-require-send-values).

Module initialization now constructs its NUL-terminated name buffer in constant
evaluation. The old unchecked 64-byte copy could overrun the buffer or leave
it without a terminator. **Breaking:** `name:` must be a constant `&str` without
NUL bytes; long and UTF-8 names are preserved. See the
[migration guide](docs/MIGRATING-3.0.md#module-names-are-constant-strings) and
[module-name example](examples/module_name.rs).

Configuration observers now require `Send` captures: a worker's locked
`CONFIG SET` invokes them on the worker thread. The Redis lock serializes
invocation, so `Sync` is not required, but non-`Send` captures shared outside
Redis were unsafe. **Breaking:** add `+ Send` to explicit callback trait
objects and replace shared `Rc` captures with thread-safe state. See the
[migration guide](docs/MIGRATING-3.0.md#configuration-observers-require-send)
and [observer example](examples/configuration_observers.rs).

| change | addition |
|---|---|
| [Notification writes](docs/KEYSPACE-NOTIFICATIONS.md) | A runnable Redis 7.2+ notification-to-stream example demonstrates deferred writes, owned callback data, database scopes, role/loading gates, propagation and teardown. Rejected post-notification jobs now drop their captures instead of leaking. |
| [Database event payloads](examples/server_event_payloads.rs) | `flush_info_event_handler` receives the flush phase and copied `FlushInfo` (`db: None` for all databases); `swapdb_event_handler` receives copied `SwapDbInfo` with both IDs after a successful swap. The phase-only flush handler remains supported. |
| [Scoped call users](examples/context_acl.rs) | `RuntimeContext::scoped_call_user` returns the root-exported `CallUserScope`. These replace `authenticate_user` and `ContextUserScope`, naming the scoped user for ACL-checked calls. Nested guards restore the latest still-active scope, including on unwind and out-of-order drops. `with_call_user` provides the closure form, preserving the context view. Forgotten scopes are cleaned up at view exit before worker unlock. Redis 8.8+ preserves a preexisting native override. |
| [Event and worker views](src/context/views.rs) | `EventContext` carries module-owned callback operations; `WorkerContext` is borrowed from locked guards; both expose `RuntimeContext` for shared calls, keys, databases, logging, and scoped ACL-call users. Only client `Context` has replies, client blocking, key-position discovery and verbatim replication. Blocked-client worker replies retain their explicit reply API. Module-less blocking calls return an error before Redis's assertion. |
| [Registration context](examples/registration.rs) | A borrowed `RegistrationContext` separates load-time command, type, configuration, and option setup from runtime `Context`. The macro supplies it to init hooks; runtime code cannot safely promote a context to registration. It forwards shared runtime and module event operations without client reply capability. |
| [Runtime keyspace subscriptions](examples/runtime_events.rs) | `Context::subscribe_to_keyspace_events` accepts a runtime mask and a `redis_event_handler!(handler)` adapter. It shares supported-flag filtering, borrowed keys, lossy event decoding, and panic protection with declarative handlers. Subscriptions require the module-owned `EventContext`, also exposed by load and command contexts; worker guards cannot register them. Custom native constructors require module ownership to preserve unload cleanup (see the migration guide). |
| [Optional command builders](examples/command_builder.rs) | Fluent command definitions with typed flags, named key positions, and required/optional ACL categories, alongside the legacy tuple syntax. The forms share base registration, validation, and panic-safe callbacks. |
| [Error and notification helpers](examples/events.rs) | `ErrorReply::code` and `ErrorCallReply::code` borrow the error prefix as bytes; `Context::notify_keyspace_event_bytes` sends non-UTF-8 event names and rejects NUL bytes. The existing text helper returns `Status::Err` on a NUL-containing name instead of panicking. |
| [Database selection helpers](examples/database.rs) | `Context::get_selected_db`, `select_db`, and `with_db`, which restores the original database after synchronous scoped access, including returned errors and unwinding. |
| [ce0c36d] | `ArgCursor`, a borrowing argument parser (upstream issue 7). |
| [b0135e0] | `Context::dbsize`, the shutdown server event, `RedisAlloc` trait derives (upstream PRs 397, 477, 386). |
| [a6841fb] | The `system-allocator-fallback` feature (upstream issue 89). |
| [5c4d6b3] | ACL command and channel checks, and ACL log entries. |
| [41238c3] | `Context::reply_with_call_reply`, `StringCallReply::is_simple_string`, and the call options `dry_run`, `replicate_to_replicas_only` and `replicate_to_aof_only`. |
| [4300c6a] | `Context::yield_now`, for long-running commands. |
| [bd4e81d] | `RedisValue::InsertionOrderedMap`. |
| [54cde09] | Memory accounting: `Context::used_memory_ratio`, `RedisString::malloc_size`, and `alloc::malloc_size`, `malloc_usable_size` and `redis_alloc_size`. |
| [0d63e82] | `Context::block_client_on_reply`, which blocks a client with reply and timeout callbacks on the main thread. |
| [a3b0f3d] | The `event_loop` module: file descriptor callbacks and one-shot callbacks on the main thread. |
| [dd25376] | `hash_set_by_string` and `hash_del_by_string`. |
| [eaaf9b2] | `RedisError::from_error`. |
| [c478791] | `panic::catch_panic`, for callbacks a module registers itself. |
| [762ab77] | `configuration::load_configurations`, for configurations registered outside `redis_module!`. |
| [813cfa0] | `RedisString::from_bytes`, `from_owned_ptr`, `retain_from_ptr` and `as_ptr`. |
| [3de40d8] | `InfoContext::get_raw`. |
| [09acfb4] | docs/MIGRATING-3.0.md. |
| [dad8637] | `RedisValue::Error(String)`, an error reply with an owned message, which can be an array element or a map value. |
| [a5eb60d] | `RedisValueKey::SimpleString`, a map key or set element replied as a simple string. |
| [d100d13] | `Context::get_command_keys` (`RedisModule_GetCommandKeysWithFlags`), `cluster::key_slot`, which computes a key's hash slot without the server, and `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash` for `ContextFlags`. |
| [dabad65] | `configuration::get_memory_default_config_value`. |

The [configuration notes](docs/CONFIGURATION.md) document registration, load
precedence, SDK argument parsing, validation, UTF-8 and binary storage, locked
reads, observers and rollback. Integration tests verify explicit Redis load
settings overriding SDK argument defaults and callbacks observing intermediate
values and rollback during a rejected multi-setting command.

The [module upgrade guide](docs/UPGRADING-MODULES.md) explains unload/load
eligibility, configuration replay, explicit per-load state initialization,
callback cleanup, platform loader behavior, and failure recovery. The
[lifecycle example](examples/lifecycle.rs) and integration tests cover a failed
load followed by recovery, immutable configuration, transient-state reset,
and native-type unload refusal even without keys. Documentation builds deny
warnings in CI after correcting existing API links.

`module_version!()` derives the module version from the caller's Cargo package
version at compile time, using `encode_module_version` and the optional
`major * 10000 + minor * 100 + patch` convention. The encoder rejects
prereleases, malformed strings, minor/patch values above 99, and `i32` overflow;
valid build metadata is ignored. Explicit integer versions remain supported.
The [hello example](examples/hello.rs) uses it in `redis_module!`.

`configuration::ParsedStringConfig<T>` validates UTF-8 string values before
publishing their raw text and parsed representation together. It integrates
with existing string configuration registration and exposes matching reads
under a Redis lock proof without cloning the parsed value.

`redis_module::milliseconds()` reads fresh Unix milliseconds through the
server module API without a context or Redis lock. It supports module workers
after API initialization at every SDK compatibility floor.

`cluster::key_for_slot` generates a tagged ASCII key for any valid hash slot,
without a server or the native canonical-name API. Its exact key names are
stable across SDK and server versions; an exhaustive compatibility fixture
pins the mapping for all 16,384 slots.

The integration harness retries confirmed TCP address-in-use failures at
`listen()` as well as `bind()`, requiring the matching socket and fatal port
diagnostics. Other startup failures propagate immediately.

## Changes that break compatibility with upstream

A module written against upstream needs changes for these; the
[migration guide](docs/MIGRATING-3.0.md) says what to write instead.

| change | breaking change |
|---|---|
| [Scoped call users](docs/MIGRATING-3.0.md#scoped-call-users) | Rename `authenticate_user` to `scoped_call_user`; the returned guard is `CallUserScope`, available at the crate root. Inner scopes now restore the outer user; `with_call_user` provides a closure form. |
| [3de40d8] | `raw` is no longer re-exported at the crate root, except `Status`, `KeyType`, `NotifyEvent`, `Version` and `ModuleOptions`. |
| [3de40d8], [ce0c36d], [813cfa0], [24cd5ff] | Functions that take raw pointers are `unsafe`: `Context::new`, `RuntimeContext::new` and `dummy`; `RedisString::new`, `from_redis_module_string`, `from_ptr` and `string_as_slice`; `decode_args`; `RedisKey::open` and `open_with_flags`; `RedisKeyWritable::open`, `open_with_flags` and `open_with_redis_string`; `InfoContext::new`; `RedisBuffer::new`; `RedisModuleIO::new`; `logging::setup_for_context` and `log_io_error`; `DefragContext::defrag_dealloc`; and in `raw` the RDB `save_*` and `load_*` helpers, `is_io_error`, `redis_log`, `call_reply_verbatim_string` and `register_info_function`. The other pointer-taking `raw` helpers and `key::verify_type` are no longer public. `Context.ctx`, `InfoContext.ctx` and `RedisString.inner` are private. |
| [ce0c36d] | `RedisString::try_as_str` borrows from the string, and `NextArg::next_str` is removed. Keyspace event handlers get the event name and key only for the callback. |
| [813cfa0] | `Context::get_current_user` returns `Option<RedisString>`; `ScanKeyCursor` callbacks get the value as `Option<&RedisString>`; `KeysCursor::scan` takes `&mut F`. |
| [0196506] | `RedisKeyWritable::delete` and `unlink` return `Result<bool, RedisError>`. |
| [dd25376] | `hash_set` and `hash_del` return `Result<usize, RedisError>`. |
| [72eaf1a] | `RedisKeyWritable::get_value` and `as_string_dma` take `&mut self`, so the reference they return borrows the key. Code that keeps that reference in the same struct as the key, the pattern upstream PR 277 kept the unbound lifetime for, no longer compiles. |
| [b29cd45], [41238c3] | `Context::call` returns `BulkString` for bulk replies, and an error for a call that fails without the `E` flag. |
| [bd4e81d], [dad8637] | `RedisValue` has new variants, `InsertionOrderedMap` and `Error`. |
| [a5eb60d] | `RedisValueKey` has a new variant, `SimpleString`. |
| [eaaf9b2] | `RedisError` converts with `From` only from a list of standard library errors. |
| [c3432c5] | The `register_*_configuration` functions return `Result<(), RedisError>`. |
| [24cd5ff] | `RedisGILGuard<T>` is `Send` only when `T` is; `ConfigurationContext` is neither `Send` nor `Sync`, and `ConfigurationValue` no longer has `Send` as a supertrait; `redis_command!` and `redis_event_handler!` take `&Context`. |
| [2444ae1] | `RedisType::raw_type` is a method; `create_data_type` takes `&Context`; invalid type names fail to compile. |
| [1c57c65] | Command flags in `redis_module!` must be a constant expression. |
| [5dbf237] | `KeyType` and `ReplyType` are `#[non_exhaustive]` with new variants; the raw enums are `#[repr(i32)]` without `FromPrimitive`. |
| [3de40d8] | `raw::export_shared_api` and `Context::export_shared_api` return `Status`. |
| [c1dc312] | `bindgen-runtime` is no longer a default feature. |
| [0e1d8f2] | The opaque handle types in `raw` no longer derive `Copy` and `Clone`. |

These compile unchanged but behave differently:

| change | behavior change |
|---|---|
| [752b2a7], [dd25376] | Keys of the wrong type reply `WRONGTYPE` from `get_value`, the hash getters, `hash_set` and `hash_del`. |
| [3cb2121] | A denied ACL key check replies `NOPERM ...`; a failed native user lookup replies `ERR the user does not exist or is disabled`. An existing account marked `off` can still pass native lookup and ACL-rule checks, so enabled state requires a separate check. |
| [b29cd45], [41238c3] | `Context::call` returns `SimpleString` only for simple string replies, so a forwarded bulk reply reaches the client as a bulk string; a call that fails without the `E` flag returns an error. |
| [7333dba] | Simple string and error replies replace CR, LF and NUL with spaces. |
| [c478791] | A command that panics gets an error reply instead of aborting the server; other callbacks log the panic. |
| [24cd5ff] | Locking a `RedisGILGuard` that is already locked panics. |
| [5dbf237] | `Status::from(c_int)` maps every value other than `REDISMODULE_OK` to `Err`. |
| [332c68a] | `RedisKey::to_raw_parts` leaves the key open for the caller. |
| [a83e6d3] | Dropping a stream iterator stops it instead of deleting the current entry. |
| [c3432c5], [762ab77] | `redis_module!` fails the load when a configuration registration fails or `LoadConfigs` rejects a value. |
| [5bf61ff] | Numeric defaults must be within the declared inclusive bounds, including module arguments after memory-unit conversion. Boolean module arguments accept only case-insensitive `yes` or `no`; invalid values fail the load. Configuration names are looked up only in the name positions of name/value pairs, so a value matching another configuration's name does not override it. |
| [efad730] | `redis_module!` reuses an existing custom ACL category instead of failing the load. Redis keeps categories after module unload, so a module can reload with its category and existing user grants intact. Only `EBUSY` is accepted; invalid names and other failures still fail the load. |
| [86b8113] | The crash report's `backtrace` field is `std::backtrace::Backtrace` output. |
| [a5eb60d] | A call reply's simple-string map key or set element converts to `RedisValueKey::SimpleString` instead of `String`, so a forwarded reply keeps it a simple string. |
| [9258efb] | An error in a call reply, also inside an array or map, converts to `RedisValue::Error` instead of `StringBuffer`, so a forwarded reply keeps it an error. |
| [955e3d4] | Under the 7.0 floor, a `#[command]` command that fails to register fails the module load, as under the other floors. |

## Build, tooling and documentation

- [Module testing patterns](docs/TESTING-MODULES.md) reuse existing event
  modules for a companion-input recipe and provide an independent parser/fuzz
  fixture. The pinned libFuzzer setup checks both system allocation and explicit
  SDK test fallback, plus refusal without fallback. Normal SDK dependencies and
  production allocator guards are unchanged.

- A [native module shipping guide](docs/SHIPPING-MODULES.md) records build
  inputs, platform limits, archive checksums and a disposable-server load check
  of the extracted artifact. It links the module upgrade/recovery guide.

- Strict documentation checks select every SDK workspace package, including
  public and internal macro crates, at each CI API floor. Public macro docs use
  qualified SDK type text and accessible links without private implementation
  references or warning suppressions; generated code is unchanged.

- The integration harness uses Redis client 1.8 as a development dependency,
  with optional features disabled. Response checks preserve binary
  versus simple strings, nested server errors and pipeline alignment; partial or
  malformed replies close their connection. RESP2/RESP3 and oldest-runtime
  controls run against native Redis 6.0 alongside the existing server matrix.
  SDK runtime dependencies and public APIs are unchanged.

- Internal API-wrapper and mixed command-list parsers use Syn 3, preserving
  existing declarations, generated registration paths and compatibility-floor
  signatures. The public macro crate uses the SDK-owned parser described above
  for its existing metadata grammar.

- Edition 2024, with `rust-version` declared and tested in CI ([cfebad5], [2daa0ea]). The MSRV is 1.88, the floor of current `redis` client and `sha2` releases; the repository pins Rust 1.100.1.
- The experimental async authentication feature uses `sha2` 0.11. `From<Infallible>` for `RedisError` is a dedicated impl that matches on the uninhabited value.
- CI pins checksum-verified Redis 7.2, 7.4 and 8.0 through 8.10 releases, caches server binaries per platform, concrete runner image and build inputs, validates the selected version, and uploads integration directories and server build logs on failure.
- CI runs on pushes to master and builds every API floor; the initial server matrix covered Redis 7.2, 7.4 and 8.0 ([e7d39ce], [2daa0ea]). The test matrix builds the default way, with the committed bindings, on the toolchain `rust-toolchain.toml` pins, and one job checks the committed bindings against bindgen ([848824a]). A job runs cargo-deny, with `Unicode-3.0` allowed ([1353e52]).
- The Docker build, which ran the `Makefile` and `sbin/` that [upstream PR 389][p389] deleted, and the `deps/readies` submodule are removed ([9b0f605]). The release workflows run only in the upstream repository ([cb78fec]). Dependabot no longer ignores bindgen 0.56 and also updates the workflow actions ([686f84c]). The build and test scripts use `--workspace` ([9e5ff10]). The crates' `repository` field names this repository ([6d21760]).
- The migration guide shows the `system-allocator-fallback` dev-dependency in the git form ([8ddccf1]), and the README says that README.upstream.md is upstream's README unchanged ([e4c5d1c]). Notes and tests corrected after a review ([ee02544]).
- Committed bindings, with bindgen optional and at 0.73 ([c1dc312], [0e1d8f2]).
- Six fewer dependencies: `nix`, `strum_macros`, `regex`, `backtrace`, `enum-primitive-derive`, `num-traits` ([86b8113], [5dbf237]).
- Version 3.0.0 for `redis-module`, `redis-module-macros` and `redis-module-macros-internals`, and 0.1.2 for `redis-module-common` ([af6611a]).
- A regression test for the string ownership leaks ([1cf82af]), and a test harness that prints the server log when a test fails or panics ([4e8efc7]).
- The [integration harness](tests/utils.rs) accepts module arguments, returns
  startup diagnostics, polls with a deadline, starts replicas, and restarts
  after saving while preserving the data directory and launch settings. It
  uses OS-selected ports, isolated directories, bounded socket probes before
  protocol traffic, and child PID verification. Fresh launches retry confirmed
  port collisions up to five times with separate directories and logs;
  restarts keep their original port. TEST_REDIS_SERVER_BIN selects the Redis
  executable.
- Logging docs that say how NUL bytes are written ([4e8efc7]), and the changelog for 3.0.0 ([1eb962a]).

[a808377]: https://github.com/RedisLabsModules/redismodule-rs/commit/a808377

[0196506]: https://github.com/joshrotenberg/redismodule-rs/commit/0196506
[09acfb4]: https://github.com/joshrotenberg/redismodule-rs/commit/09acfb4
[0d63e82]: https://github.com/joshrotenberg/redismodule-rs/commit/0d63e82
[0e1d8f2]: https://github.com/joshrotenberg/redismodule-rs/commit/0e1d8f2
[113216b]: https://github.com/joshrotenberg/redismodule-rs/commit/113216b
[1353e52]: https://github.com/joshrotenberg/redismodule-rs/commit/1353e52
[1c57c65]: https://github.com/joshrotenberg/redismodule-rs/commit/1c57c65
[1cf82af]: https://github.com/joshrotenberg/redismodule-rs/commit/1cf82af
[1d7aab1]: https://github.com/joshrotenberg/redismodule-rs/commit/1d7aab1
[1eb962a]: https://github.com/joshrotenberg/redismodule-rs/commit/1eb962a
[2444ae1]: https://github.com/joshrotenberg/redismodule-rs/commit/2444ae1
[24cd5ff]: https://github.com/joshrotenberg/redismodule-rs/commit/24cd5ff
[2daa0ea]: https://github.com/joshrotenberg/redismodule-rs/commit/2daa0ea
[332c68a]: https://github.com/joshrotenberg/redismodule-rs/commit/332c68a
[3700a31]: https://github.com/joshrotenberg/redismodule-rs/commit/3700a31
[3cb2121]: https://github.com/joshrotenberg/redismodule-rs/commit/3cb2121
[3de40d8]: https://github.com/joshrotenberg/redismodule-rs/commit/3de40d8
[41238c3]: https://github.com/joshrotenberg/redismodule-rs/commit/41238c3
[4300c6a]: https://github.com/joshrotenberg/redismodule-rs/commit/4300c6a
[4e8efc7]: https://github.com/joshrotenberg/redismodule-rs/commit/4e8efc7
[54cde09]: https://github.com/joshrotenberg/redismodule-rs/commit/54cde09
[5bf61ff]: https://github.com/joshrotenberg/redismodule-rs/commit/5bf61ff
[5c4d6b3]: https://github.com/joshrotenberg/redismodule-rs/commit/5c4d6b3
[5dbf237]: https://github.com/joshrotenberg/redismodule-rs/commit/5dbf237
[686f84c]: https://github.com/joshrotenberg/redismodule-rs/commit/686f84c
[68b33ab]: https://github.com/joshrotenberg/redismodule-rs/commit/68b33ab
[6d21760]: https://github.com/joshrotenberg/redismodule-rs/commit/6d21760
[72eaf1a]: https://github.com/joshrotenberg/redismodule-rs/commit/72eaf1a
[7333dba]: https://github.com/joshrotenberg/redismodule-rs/commit/7333dba
[752b2a7]: https://github.com/joshrotenberg/redismodule-rs/commit/752b2a7
[762ab77]: https://github.com/joshrotenberg/redismodule-rs/commit/762ab77
[813cfa0]: https://github.com/joshrotenberg/redismodule-rs/commit/813cfa0
[848824a]: https://github.com/joshrotenberg/redismodule-rs/commit/848824a
[86b8113]: https://github.com/joshrotenberg/redismodule-rs/commit/86b8113
[8ddccf1]: https://github.com/joshrotenberg/redismodule-rs/commit/8ddccf1
[9258efb]: https://github.com/joshrotenberg/redismodule-rs/commit/9258efb
[955e3d4]: https://github.com/joshrotenberg/redismodule-rs/commit/955e3d4
[9b0f605]: https://github.com/joshrotenberg/redismodule-rs/commit/9b0f605
[9e5ff10]: https://github.com/joshrotenberg/redismodule-rs/commit/9e5ff10
[9ea85f4]: https://github.com/joshrotenberg/redismodule-rs/commit/9ea85f4
[a3b0f3d]: https://github.com/joshrotenberg/redismodule-rs/commit/a3b0f3d
[a5eb60d]: https://github.com/joshrotenberg/redismodule-rs/commit/a5eb60d
[a6841fb]: https://github.com/joshrotenberg/redismodule-rs/commit/a6841fb
[a83e6d3]: https://github.com/joshrotenberg/redismodule-rs/commit/a83e6d3
[af6611a]: https://github.com/joshrotenberg/redismodule-rs/commit/af6611a
[b0135e0]: https://github.com/joshrotenberg/redismodule-rs/commit/b0135e0
[b29cd45]: https://github.com/joshrotenberg/redismodule-rs/commit/b29cd45
[b6371e9]: https://github.com/joshrotenberg/redismodule-rs/commit/b6371e9
[bd4e81d]: https://github.com/joshrotenberg/redismodule-rs/commit/bd4e81d
[c1dc312]: https://github.com/joshrotenberg/redismodule-rs/commit/c1dc312
[c3432c5]: https://github.com/joshrotenberg/redismodule-rs/commit/c3432c5
[c478791]: https://github.com/joshrotenberg/redismodule-rs/commit/c478791
[cb78fec]: https://github.com/joshrotenberg/redismodule-rs/commit/cb78fec
[ce0c36d]: https://github.com/joshrotenberg/redismodule-rs/commit/ce0c36d
[cfebad5]: https://github.com/joshrotenberg/redismodule-rs/commit/cfebad5
[d100d13]: https://github.com/joshrotenberg/redismodule-rs/commit/d100d13
[d2f790a]: https://github.com/joshrotenberg/redismodule-rs/commit/d2f790a
[d742fec]: https://github.com/joshrotenberg/redismodule-rs/commit/d742fec
[dabad65]: https://github.com/joshrotenberg/redismodule-rs/commit/dabad65
[dad8637]: https://github.com/joshrotenberg/redismodule-rs/commit/dad8637
[dd25376]: https://github.com/joshrotenberg/redismodule-rs/commit/dd25376
[e074cdb]: https://github.com/joshrotenberg/redismodule-rs/commit/e074cdb
[e4c5d1c]: https://github.com/joshrotenberg/redismodule-rs/commit/e4c5d1c
[e7d39ce]: https://github.com/joshrotenberg/redismodule-rs/commit/e7d39ce
[e81393d]: https://github.com/joshrotenberg/redismodule-rs/commit/e81393d
[eaaf9b2]: https://github.com/joshrotenberg/redismodule-rs/commit/eaaf9b2
[ee02544]: https://github.com/joshrotenberg/redismodule-rs/commit/ee02544
[efad730]: https://github.com/joshrotenberg/redismodule-rs/commit/efad730
[i7]: https://github.com/RedisLabsModules/redismodule-rs/issues/7
[i89]: https://github.com/RedisLabsModules/redismodule-rs/issues/89
[i134]: https://github.com/RedisLabsModules/redismodule-rs/issues/134
[i150]: https://github.com/RedisLabsModules/redismodule-rs/issues/150
[i205]: https://github.com/RedisLabsModules/redismodule-rs/issues/205
[i234]: https://github.com/RedisLabsModules/redismodule-rs/issues/234
[i246]: https://github.com/RedisLabsModules/redismodule-rs/issues/246
[i251]: https://github.com/RedisLabsModules/redismodule-rs/issues/251
[i287]: https://github.com/RedisLabsModules/redismodule-rs/issues/287
[i332]: https://github.com/RedisLabsModules/redismodule-rs/issues/332
[i351]: https://github.com/RedisLabsModules/redismodule-rs/issues/351
[i358]: https://github.com/RedisLabsModules/redismodule-rs/issues/358
[i365]: https://github.com/RedisLabsModules/redismodule-rs/issues/365
[i378]: https://github.com/RedisLabsModules/redismodule-rs/issues/378
[i404]: https://github.com/RedisLabsModules/redismodule-rs/issues/404
[i416]: https://github.com/RedisLabsModules/redismodule-rs/issues/416
[i471]: https://github.com/RedisLabsModules/redismodule-rs/issues/471
[i473]: https://github.com/RedisLabsModules/redismodule-rs/issues/473
[p85]: https://github.com/RedisLabsModules/redismodule-rs/pull/85
[p93]: https://github.com/RedisLabsModules/redismodule-rs/pull/93
[p247]: https://github.com/RedisLabsModules/redismodule-rs/pull/247
[p269]: https://github.com/RedisLabsModules/redismodule-rs/pull/269
[p277]: https://github.com/RedisLabsModules/redismodule-rs/pull/277
[p348]: https://github.com/RedisLabsModules/redismodule-rs/pull/348
[p360]: https://github.com/RedisLabsModules/redismodule-rs/pull/360
[p361]: https://github.com/RedisLabsModules/redismodule-rs/pull/361
[p368]: https://github.com/RedisLabsModules/redismodule-rs/pull/368
[p375]: https://github.com/RedisLabsModules/redismodule-rs/pull/375
[p386]: https://github.com/RedisLabsModules/redismodule-rs/pull/386
[p389]: https://github.com/RedisLabsModules/redismodule-rs/pull/389
[p397]: https://github.com/RedisLabsModules/redismodule-rs/pull/397
[p417]: https://github.com/RedisLabsModules/redismodule-rs/pull/417
[p420]: https://github.com/RedisLabsModules/redismodule-rs/pull/420
[p427]: https://github.com/RedisLabsModules/redismodule-rs/pull/427
[p432]: https://github.com/RedisLabsModules/redismodule-rs/pull/432
[p467]: https://github.com/RedisLabsModules/redismodule-rs/pull/467
[p476]: https://github.com/RedisLabsModules/redismodule-rs/pull/476
[p477]: https://github.com/RedisLabsModules/redismodule-rs/pull/477
[p483]: https://github.com/RedisLabsModules/redismodule-rs/pull/483
[p486]: https://github.com/RedisLabsModules/redismodule-rs/pull/486
[p487]: https://github.com/RedisLabsModules/redismodule-rs/pull/487
[p488]: https://github.com/RedisLabsModules/redismodule-rs/pull/488
[p489]: https://github.com/RedisLabsModules/redismodule-rs/pull/489
[p490]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/490

[p100]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/100
[p168]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/168
[p169]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/169
[p193]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/193
[p228]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/228
[p229]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/229
[p240]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/240
[p245]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/245
[p325]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/325
[p336]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/336
[p354]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/354
[p374]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/374
[p391]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/391
[p400]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/400
[p405]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/405
[p431]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/431
[p437]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/437
[p442]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/442
[p444]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/444
[p446]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/446
[p452]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/452
[p459]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/459
[p466]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/466
[p469]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/469
[p482]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/482
[p484]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/484

[p491]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/491
[p492]: https://redirect.github.com/RedisLabsModules/redismodule-rs/pull/492
