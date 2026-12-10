# Timers and the event loop

Everything here runs on Redis's main thread: timers that fire later, work
handed over from other threads, file descriptors Redis watches for the
module, and yielding from a long command.

## Timers

`ctx.create_timer(period, callback, data)` runs `callback` once on the main
thread after `period`, passing it an `EventContext` and `data`. It returns a
`TimerHandle<T>`, which can be cloned and stored. The callback and the data
must be `Send + 'static`. From
[examples/timer.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/timer.rs):

```rust,ignore
{{#include ../../examples/timer.rs:create}}
```

The example keeps handles in a
`RedisGILGuard<BTreeMap<u64, TimerHandle<String>>>` so later commands can
find them by ID.

`ctx.cancel_timer(&handle)` cancels a pending timer and returns its data as
`Some(data)`, or `None` if the timer already fired or was cancelled.
`ctx.timer_remaining(&handle)` returns the time left as
`Option<Duration>`. Both return a `Result` for API errors:

```rust,ignore
{{#include ../../examples/timer.rs:query}}
```

Rules for timers:

- Create them on the main thread, from a command, an event or another
  timer. A worker that holds the lock still gets an error, because the
  event loop is not thread safe.
- Do not create them in `init`. Redis can still reject the load after
  `init` returns, so the SDK refuses timers until loading finishes. Start a
  periodic task from the first command or a server event instead.
- A zero period runs on a later turn of the event loop.
- A timer runs once. For periodic work, create the next timer from the
  callback.

Pending timers can keep a module from unloading; see
[Shipping and upgrading](shipping.md).

## Running code on the main thread from any thread

`event_loop::add_one_shot(callback)` asks Redis to run `callback` once on
the main thread, with the lock held. Any thread can call it. It needs Redis
7.0. From
[examples/event_loop.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/event_loop.rs):

```rust,ignore
{{#include ../../examples/event_loop.rs:one_shot}}
```

Unlike `ThreadSafeContext::lock`, the worker does not wait for the lock.
Unlike a timer, it can be scheduled from a worker.

## Watching file descriptors

`event_loop::add(fd, mask, callback)` watches a file descriptor that the
module owns and runs `callback` on the main thread when it becomes
readable or writable, as `EventLoopMask::READABLE` and
`EventLoopMask::WRITABLE` select. `event_loop::remove(fd, mask)` stops
watching. Both are `unsafe`: call them on the main thread, never pass a
descriptor Redis uses, and remove the descriptor before closing it. They
need Redis 7.0.

```rust,ignore
{{#include ../../examples/event_loop.rs:fd}}
```

## Yielding from a long command

A command that must run for a long time can call
`ctx.yield_now(mode, busy_reply)` periodically to let Redis process events.
It needs Redis 7.0 and does nothing until the command has run for
`busy-reply-threshold`. From
[examples/yield.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/yield.rs):

```rust,ignore
{{#include ../../examples/yield.rs:busy}}
```

`YieldMode::Events` processes file events such as replication traffic and
new connections, but no client commands. `YieldMode::Clients` also lets
clients run commands: most get `-BUSY` with the text you pass, and commands
flagged `allow-busy` run.

Other module callbacks can run during a yield and can change keys. Do not
hold borrowed key data or a lock those callbacks take across the call.
Workers cannot yield.
