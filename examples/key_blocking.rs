//! Key-based blocking with owned waiters and guarded callbacks.
//!
//! `keyblock.wait timeout_ms minimum mode key [key ...]` waits for a list to
//! contain `minimum` entries. Zero timeout means no deadline. `mode` is normally
//! `normal`; `writer` replies through the reply writer instead of returning a
//! value, and the other modes exercise callback, writer and destructor refusal
//! paths.

use redis_module::{
    CallOptionResp, CallOptionsBuilder, CallReply, CommandFlags, Context, ErrorReply, EventContext,
    KeyBlockingResult, KeyBlockingTimeout, KeyRange, NextArg, RedisError, RedisResult, RedisString,
    RedisValue, RegistrationContext, Status, YieldMode, raw, redis_command, redis_module,
};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

static LIVE: AtomicI64 = AtomicI64::new(0);
static DROPS: AtomicI64 = AtomicI64::new(0);
static READY: AtomicI64 = AtomicI64::new(0);
static TIMEOUTS: AtomicI64 = AtomicI64::new(0);
static DELETE_FLAG: AtomicBool = AtomicBool::new(false);
static LOAD_TEST: AtomicBool = AtomicBool::new(false);
static UNLOAD_TEST: AtomicBool = AtomicBool::new(false);
static LOAD_ATTEMPT: AtomicBool = AtomicBool::new(false);
static SECOND_REJECTED: AtomicBool = AtomicBool::new(false);
static WRITE_REFUSED: AtomicBool = AtomicBool::new(false);
static FORWARD_REFUSALS: AtomicI64 = AtomicI64::new(0);

#[derive(Clone, Copy)]
enum WholeCase {
    Return,
    Error,
    Panic,
    Twice,
    None,
    Array,
    Key,
    Forward,
    Message,
    Preflight,
    RefuseDirect,
    RefuseTyped,
    RefuseReturn,
    RefuseRearm,
    RefuseUnblockNone,
    RefuseUnblockPanic,
    PartialMix,
    CompleteMix,
    TypedAfter,
    Nested,
    UnblockBefore,
    UnblockAfter,
}

fn whole_case(name: &str) -> Result<WholeCase, RedisError> {
    Ok(match name {
        "return" => WholeCase::Return,
        "error" => WholeCase::Error,
        "panic" => WholeCase::Panic,
        "twice" => WholeCase::Twice,
        "none" => WholeCase::None,
        "array" => WholeCase::Array,
        "key" => WholeCase::Key,
        "forward" => WholeCase::Forward,
        "message" => WholeCase::Message,
        "preflight" => WholeCase::Preflight,
        "refuse-direct" => WholeCase::RefuseDirect,
        "refuse-typed" => WholeCase::RefuseTyped,
        "refuse-return" => WholeCase::RefuseReturn,
        "refuse-rearm" => WholeCase::RefuseRearm,
        "refuse-unblock-none" => WholeCase::RefuseUnblockNone,
        "refuse-unblock-panic" => WholeCase::RefuseUnblockPanic,
        "partial-mix" => WholeCase::PartialMix,
        "complete-mix" => WholeCase::CompleteMix,
        "typed-after" => WholeCase::TypedAfter,
        "nested" => WholeCase::Nested,
        "unblock-before" => WholeCase::UnblockBefore,
        "unblock-after" => WholeCase::UnblockAfter,
        _ => return Err(RedisError::Str("ERR unknown whole reply case")),
    })
}

#[derive(Clone, Copy)]
enum Mode {
    Normal,
    AutoMemory,
    PanicReady,
    PanicTimeout,
    PanicDrop,
    NoReplyReady,
    NoReplyTimeout,
    Writer,
    WriterIncomplete,
    WriterError,
    WriterNested,
    WriterTwice,
    WriterPanic,
    WriterKeepWaiting,
    WriterErrorAfter,
    WriterTimeoutError,
    WriterUnblockAfter,
    WriterUnblockBefore,
    UnblockError,
    Whole,
    WholeReturned,
    WholeTyped,
    WholeProbe(WholeCase),
}

struct Waiter {
    keys: Vec<Vec<u8>>,
    minimum: usize,
    mode: Mode,
}

struct BadPanicPayload;
impl Drop for BadPanicPayload {
    fn drop(&mut self) {
        panic!("the caught panic payload must not be dropped");
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::SeqCst);
        DROPS.fetch_add(1, Ordering::SeqCst);
        if matches!(self.mode, Mode::PanicDrop) {
            std::panic::panic_any(BadPanicPayload);
        }
    }
}

fn drop_waiter(waiter: Waiter) {
    if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(waiter))) {
        // Match the SDK boundary: panic payload destructors may panic too.
        std::mem::forget(payload);
    }
}

// ANCHOR: ready
fn read_ready(ctx: &Context, waiter: &Waiter) -> Result<Option<RedisValue>, RedisError> {
    for key in &waiter.keys {
        let len = match ctx.call("LLEN", &[key.as_slice()])? {
            RedisValue::Integer(len) => len,
            _ => return Err(RedisError::Str("ERR unexpected LLEN reply")),
        };
        if usize::try_from(len).is_ok_and(|len| len >= waiter.minimum) {
            let args: [&[u8]; 3] = [key.as_slice(), b"0", b"-1"];
            return Ok(Some(RedisValue::Array(vec![
                RedisValue::StringBuffer(key.clone()),
                ctx.call("LRANGE", &args)?,
            ])));
        }
    }
    Ok(None)
}
// ANCHOR_END: ready

fn on_ready(ctx: &Context, waiter: &mut Waiter) -> Result<Option<RedisValue>, RedisError> {
    READY.fetch_add(1, Ordering::SeqCst);
    let ready_key = ctx
        .blocked_client_ready_key()?
        .ok_or(RedisError::Str("ERR ready callback has no ready key"))?;
    if !waiter.keys.iter().any(|key| key == ready_key.as_slice()) {
        return Err(RedisError::Str("ERR unexpected ready key"));
    }
    match waiter.mode {
        Mode::WholeReturned => return Ok(Some(RedisValue::SimpleStringStatic("first"))),
        Mode::WholeTyped => {
            ctx.key_blocking_reply()?
                .value(RedisValue::SimpleStringStatic("first"))?;
            return Ok(Some(RedisValue::NoReply));
        }
        Mode::WholeProbe(case) => return whole_probe(ctx, waiter, case, true),
        Mode::Whole => {
            ctx.reply_simple_string("first");
            return Ok(Some(RedisValue::NoReply));
        }
        Mode::PanicReady => std::panic::panic_any(BadPanicPayload),
        Mode::NoReplyReady => return Ok(Some(RedisValue::NoReply)),
        Mode::WriterIncomplete
        | Mode::WriterError
        | Mode::WriterNested
        | Mode::WriterTwice
        | Mode::WriterPanic
        | Mode::WriterKeepWaiting
        | Mode::WriterErrorAfter
        | Mode::WriterUnblockAfter
        | Mode::WriterUnblockBefore
        | Mode::UnblockError => return write_broken(ctx, waiter.mode),
        _ => {}
    }
    if matches!(ctx.call("EXISTS", &[&ready_key])?, RedisValue::Integer(0)) {
        return Err(RedisError::Str("ERR the blocked key was deleted"));
    }
    if matches!(waiter.mode, Mode::Writer) {
        return write_ready(ctx, waiter);
    }
    read_ready(ctx, waiter)
}

fn whole_probe(
    ctx: &Context,
    waiter: &mut Waiter,
    case: WholeCase,
    ready: bool,
) -> Result<Option<RedisValue>, RedisError> {
    if !ready
        && matches!(
            case,
            WholeCase::UnblockBefore | WholeCase::RefuseUnblockNone | WholeCase::RefuseUnblockPanic
        )
    {
        return Ok(Some(RedisValue::Integer(23)));
    }
    match case {
        WholeCase::PartialMix | WholeCase::CompleteMix => {
            let mut writer = ctx.key_blocking_reply()?;
            if matches!(case, WholeCase::PartialMix) {
                writer.array(2)?;
                writer.integer(1)?;
            } else {
                writer.integer(17)?;
            }
            WRITE_REFUSED.store(
                ctx.reply(Ok(RedisValue::Integer(99))) == Status::Err,
                Ordering::SeqCst,
            );
            if matches!(case, WholeCase::PartialMix) {
                writer.integer(2)?;
            }
            return Ok(Some(RedisValue::NoReply));
        }
        WholeCase::Preflight => {
            ctx.reply_with_call_reply(&Ok(CallReply::Unknown))
                .expect_err("no native reply");
            return Ok(Some(RedisValue::Integer(17)));
        }
        WholeCase::RefuseDirect
        | WholeCase::RefuseTyped
        | WholeCase::RefuseReturn
        | WholeCase::RefuseRearm
        | WholeCase::RefuseUnblockNone
        | WholeCase::RefuseUnblockPanic => {
            ctx.call("SADD", &["keyblock:whole:set", "a"])?;
            let reply = ctx.call_ext(
                "SMEMBERS",
                &CallOptionsBuilder::new()
                    .resp(CallOptionResp::Resp3)
                    .build(),
                &["keyblock:whole:set"],
            );
            ctx.reply_with_call_reply(&reply)
                .expect_err("native RESP3-to-RESP2 refusal");
            FORWARD_REFUSALS.fetch_add(1, Ordering::SeqCst);
            match case {
                WholeCase::RefuseTyped => {
                    ctx.key_blocking_reply()?.integer(17)?;
                    return Ok(Some(RedisValue::NoReply));
                }
                WholeCase::RefuseReturn => return Ok(Some(RedisValue::Integer(17))),
                WholeCase::RefuseRearm if waiter.minimum == 1 => {
                    waiter.minimum += 1;
                    return Ok(None);
                }
                WholeCase::RefuseUnblockNone | WholeCase::RefuseUnblockPanic => {
                    unblock_self(ctx, "TIMEOUT")?;
                    if matches!(case, WholeCase::RefuseUnblockPanic) {
                        panic!("after rolled-back refusal");
                    }
                    return Ok(None);
                }
                _ => {}
            }
        }
        WholeCase::UnblockBefore => {
            unblock_self(ctx, "TIMEOUT")?;
            WRITE_REFUSED.store(
                ctx.reply(Ok(RedisValue::Integer(17))) == Status::Err,
                Ordering::SeqCst,
            );
            return Ok(Some(RedisValue::NoReply));
        }
        WholeCase::Forward => {
            let reply = ctx.call_ext("ECHO", &CallOptionsBuilder::new().build(), &["first"]);
            ctx.reply_with_call_reply(&reply)?;
            ctx.reply_with_call_reply(&reply)
                .expect_err("second forwarding refused");
            return Ok(Some(RedisValue::Integer(99)));
        }
        WholeCase::Message => {
            ctx.reply_with_call_reply(&Err(ErrorReply::Message("ERR first".into())))?;
            return Ok(Some(RedisValue::Integer(99)));
        }
        WholeCase::Array => {
            ctx.reply(Ok(RedisValue::Array(vec![
                RedisValue::Integer(17),
                RedisValue::NoReply,
                RedisValue::Array(vec![]),
            ])));
            return Ok(Some(RedisValue::Integer(99)));
        }
        WholeCase::Key => {
            ctx.reply_with_key(redis_module::redisvalue::RedisValueKey::Integer(17));
            return Ok(Some(RedisValue::Integer(99)));
        }
        WholeCase::Nested => {
            if !matches!(
                ctx.call("keyblock.inner", &[] as &[&str])?,
                RedisValue::Integer(31)
            ) {
                return Err(RedisError::Str("ERR wrong nested reply"));
            }
        }
        _ => {}
    }
    ctx.reply(Ok(RedisValue::Integer(17)));
    match case {
        WholeCase::Error => Err(RedisError::Str("ERR second")),
        WholeCase::Panic => panic!("after complete whole reply"),
        WholeCase::None => Ok(None),
        WholeCase::Twice => {
            WRITE_REFUSED.store(
                ctx.reply(Ok(RedisValue::Integer(99))) == Status::Err,
                Ordering::SeqCst,
            );
            Ok(Some(RedisValue::Integer(99)))
        }
        WholeCase::TypedAfter => {
            WRITE_REFUSED.store(
                ctx.key_blocking_reply()?.integer(99).is_err(),
                Ordering::SeqCst,
            );
            Ok(Some(RedisValue::NoReply))
        }
        WholeCase::UnblockAfter => {
            // Exercise nested cancellation from readiness only. Redis itself
            // is already finalizing a native timeout in the timeout role.
            if ready {
                unblock_self(ctx, "TIMEOUT")?;
            }
            Ok(Some(RedisValue::NoReply))
        }
        _ => Ok(Some(RedisValue::Integer(99))),
    }
}

/// Writes the reply `read_ready` would return through the reply writer, one
/// element at a time, or keeps waiting if no list is long enough yet.
fn write_ready(ctx: &Context, waiter: &Waiter) -> Result<Option<RedisValue>, RedisError> {
    let Some(RedisValue::Array(mut parts)) = read_ready(ctx, waiter)? else {
        return Ok(None);
    };
    let (Some(RedisValue::Array(items)), Some(RedisValue::StringBuffer(key))) =
        (parts.pop(), parts.pop())
    else {
        return Err(RedisError::Str("ERR unexpected ready reply"));
    };
    let mut reply = ctx.key_blocking_reply()?;
    reply.array(2)?;
    reply.string(&ctx.create_string(key))?;
    reply.array(items.len())?;
    for item in items {
        reply.value(item)?;
    }
    Ok(Some(RedisValue::NoReply))
}

/// Misuses the reply writer, as a module with a bug would.
fn write_broken(ctx: &Context, mode: Mode) -> Result<Option<RedisValue>, RedisError> {
    let mut reply = ctx.key_blocking_reply()?;
    match mode {
        // [one, then two owed elements]
        Mode::WriterIncomplete => {
            reply.array(3)?;
            reply.bulk(b"one")?;
            Ok(Some(RedisValue::NoReply))
        }
        Mode::WriterError => {
            reply.array(3)?;
            reply.bulk(b"one")?;
            Err(RedisError::Str("ERR the reader stopped early"))
        }
        // [[one, then two owed members], then one owed element]
        Mode::WriterNested => {
            reply.array(2)?;
            reply.set(3)?;
            reply.bulk(b"one")?;
            Ok(Some(RedisValue::NoReply))
        }
        Mode::WriterTwice => {
            reply.integer(1)?;
            WRITE_REFUSED.store(
                reply
                    .integer(2)
                    .is_err_and(|error| error.to_string().contains("reply is already complete"))
                    && reply.is_complete(),
                Ordering::SeqCst,
            );
            // A second reply: the SDK logs and drops it.
            Ok(Some(RedisValue::Integer(3)))
        }
        Mode::WriterPanic => {
            reply.array(2)?;
            reply.bulk(b"one")?;
            std::panic::panic_any(BadPanicPayload)
        }
        // A written reply finishes the wait, whatever the callback returns.
        Mode::WriterKeepWaiting => {
            reply.integer(5)?;
            Ok(None)
        }
        Mode::WriterErrorAfter => {
            reply.integer(5)?;
            Err(RedisError::Str("ERR a second reply"))
        }
        // The nested timeout finds the reply claimed and sends nothing.
        Mode::WriterUnblockAfter => {
            reply.array(2)?;
            reply.bulk(b"one")?;
            unblock_self(ctx, "TIMEOUT")?;
            reply.bulk(b"two")?;
            Ok(Some(RedisValue::NoReply))
        }
        // The nested timeout replies first, so the writer is refused.
        Mode::WriterUnblockBefore => {
            unblock_self(ctx, "TIMEOUT")?;
            WRITE_REFUSED.store(
                reply
                    .integer(1)
                    .is_err_and(|error| error.to_string().contains("already has its reply")),
                Ordering::SeqCst,
            );
            Ok(Some(RedisValue::Integer(2)))
        }
        // Redis replies -UNBLOCKED itself, without the timeout callback.
        Mode::UnblockError => {
            unblock_self(ctx, "ERROR")?;
            Ok(Some(RedisValue::Integer(2)))
        }
        _ => unreachable!("not a broken writer mode"),
    }
}

/// Unblocks this callback's own client through a nested `CLIENT UNBLOCK`.
fn unblock_self(ctx: &Context, how: &str) -> Result<(), RedisError> {
    let get_id =
        unsafe { raw::RedisModule_GetClientId }.ok_or(RedisError::Str("ERR no client id API"))?;
    let id = unsafe { get_id(ctx.get_raw()) }.to_string();
    match ctx.call("CLIENT", &["UNBLOCK", id.as_str(), how])? {
        RedisValue::Integer(1) => Ok(()),
        reply => Err(RedisError::String(format!(
            "ERR CLIENT UNBLOCK replied {reply:?}"
        ))),
    }
}

fn on_timeout(ctx: &Context, waiter: &mut Waiter) -> RedisResult {
    TIMEOUTS.fetch_add(1, Ordering::SeqCst);
    match waiter.mode {
        Mode::WholeReturned => Ok(RedisValue::SimpleStringStatic("first")),
        Mode::WholeTyped => {
            ctx.key_blocking_reply()?
                .value(RedisValue::SimpleStringStatic("first"))?;
            Ok(RedisValue::NoReply)
        }
        Mode::WholeProbe(case) => {
            whole_probe(ctx, waiter, case, false).map(|reply| reply.unwrap_or(RedisValue::NoReply))
        }
        Mode::Whole => {
            ctx.reply_simple_string("first");
            Ok(RedisValue::NoReply)
        }
        Mode::PanicTimeout => std::panic::panic_any(BadPanicPayload),
        Mode::NoReplyTimeout => Ok(RedisValue::NoReply),
        Mode::WriterTimeoutError => {
            let mut reply = ctx.key_blocking_reply()?;
            reply.array(2)?;
            reply.bulk(b"one")?;
            Err(RedisError::Str("ERR the reader stopped early"))
        }
        Mode::Writer => {
            // A RESP2 client gets the map as a flat array.
            let mut reply = ctx.key_blocking_reply()?;
            reply.map(1)?;
            reply.bulk(b"timeouts")?;
            reply.integer(TIMEOUTS.load(Ordering::SeqCst))?;
            Ok(RedisValue::NoReply)
        }
        _ => Ok(RedisValue::NullArray),
    }
}

fn wait(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let mut args = args.into_iter().skip(1);
    let timeout = KeyBlockingTimeout::try_from(args.next_i64()?)?;
    let minimum = usize::try_from(args.next_u64()?)
        .ok()
        .filter(|minimum| *minimum > 0)
        .ok_or(RedisError::Str("ERR minimum list length must be positive"))?;
    let mode = match args.next_string()?.as_str() {
        "normal" => Mode::Normal,
        "auto-memory" => Mode::AutoMemory,
        "panic-ready" => Mode::PanicReady,
        "panic-timeout" => Mode::PanicTimeout,
        "panic-drop" => Mode::PanicDrop,
        "no-reply-ready" => Mode::NoReplyReady,
        "no-reply-timeout" => Mode::NoReplyTimeout,
        "writer" => Mode::Writer,
        "writer-incomplete" => Mode::WriterIncomplete,
        "writer-error" => Mode::WriterError,
        "writer-nested" => Mode::WriterNested,
        "writer-twice" => Mode::WriterTwice,
        "writer-panic" => Mode::WriterPanic,
        "writer-keep-waiting" => Mode::WriterKeepWaiting,
        "writer-error-after" => Mode::WriterErrorAfter,
        "writer-timeout-error" => Mode::WriterTimeoutError,
        "writer-unblock-after" => Mode::WriterUnblockAfter,
        "writer-unblock-before" => Mode::WriterUnblockBefore,
        "unblock-error" => Mode::UnblockError,
        "whole" => Mode::Whole,
        "return-whole" => Mode::WholeReturned,
        "writer-whole" => Mode::WholeTyped,
        mode if mode.starts_with("whole-") => Mode::WholeProbe(whole_case(&mode[6..])?),
        _ => return Err(RedisError::Str("ERR unknown waiter mode")),
    };
    let keys: Vec<_> = args.collect();
    if matches!(mode, Mode::AutoMemory) {
        // No call replies or raw native owners escape this command context;
        // the blocked waiter contains only copied Rust bytes.
        unsafe { ctx.auto_memory() };
    }
    let waiter = Waiter {
        keys: keys.iter().map(|key| key.as_slice().to_vec()).collect(),
        minimum,
        mode,
    };
    LIVE.fetch_add(1, Ordering::SeqCst);
    match read_ready(ctx, &waiter) {
        Ok(Some(reply)) => {
            drop_waiter(waiter);
            return Ok(reply);
        }
        Err(error) => {
            drop_waiter(waiter);
            return Err(error);
        }
        Ok(None) => {}
    }
    // ANCHOR: block_on_keys
    let keys: Vec<_> = keys.iter().collect();
    let outcome = ctx.block_client_on_keys(&keys, timeout, true, waiter, on_ready, on_timeout);
    if LOAD_TEST.load(Ordering::SeqCst) {
        LOAD_ATTEMPT.store(true, Ordering::SeqCst);
    }
    match outcome? {
        KeyBlockingResult::Blocked { unblock_on_delete } => {
            DELETE_FLAG.store(unblock_on_delete, Ordering::SeqCst);
            Ok(RedisValue::NoReply)
        }
        KeyBlockingResult::Denied(waiter) => {
            // Native blocking reads are non-blocking in MULTI and scripts.
            let reply =
                read_ready(ctx, &waiter).map(|value| value.unwrap_or(RedisValue::NullArray));
            drop_waiter(waiter);
            reply
        }
    }
    // ANCHOR_END: block_on_keys
}

fn double_key(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let first = wait(ctx, args.clone())?;
    if first == RedisValue::NoReply {
        SECOND_REJECTED.store(
            wait(ctx, args).is_err_and(|error| error.to_string().contains("already blocked")),
            Ordering::SeqCst,
        );
    }
    Ok(first)
}

fn plain_then_key(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let first = ctx.block_client()?;
    SECOND_REJECTED.store(
        wait(ctx, args).is_err_and(|error| error.to_string().contains("already blocked")),
        Ordering::SeqCst,
    );
    drop(first);
    Ok(RedisValue::SimpleStringStatic("OK"))
}

fn key_then_plain(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let first = wait(ctx, args)?;
    if first == RedisValue::NoReply {
        SECOND_REJECTED.store(
            ctx.block_client()
                .is_err_and(|error| error.to_string().contains("already blocked")),
            Ordering::SeqCst,
        );
    }
    Ok(first)
}

// ANCHOR: signal
fn signal(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let mut args = args.into_iter().skip(1);
    let key = args.next_arg()?;
    args.done()?;
    ctx.signal_key_as_ready(&key)?;
    Ok(RedisValue::SimpleStringStatic("OK"))
}
// ANCHOR_END: signal

fn call_wait(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let mut args = args.into_iter().skip(1);
    let key = args.next_arg()?;
    args.done()?;
    let args: [&[u8]; 4] = [b"0", b"1", b"normal", key.as_slice()];
    ctx.call("keyblock.wait", &args)
}

// Use the native K call deliberately: the SDK's call_blocking correctly
// refuses OnLoad before invoking the command, which would miss this regression.
// On a broken implementation abort a promise and keep the module mapped.
enum KCall {
    Unsupported,
    Denied,
    Unexpected,
}

fn native_call_wait_k(ctx: &EventContext, key: &RedisString) -> KCall {
    unsafe {
        let (Some(call), Some(kind), Some(free), Some(abort)) = (
            raw::RedisModule_Call,
            raw::RedisModule_CallReplyType,
            raw::RedisModule_FreeCallReply,
            raw::RedisModule_CallReplyPromiseAbort,
        ) else {
            return KCall::Unsupported;
        };
        let args = [
            ctx.create_string("0"),
            ctx.create_string("1"),
            ctx.create_string("normal"),
        ];
        let mut argv = [
            args[0].as_ptr(),
            args[1].as_ptr(),
            args[2].as_ptr(),
            key.as_ptr(),
        ];
        let reply = call(
            ctx.get_raw(),
            c"keyblock.wait".as_ptr(),
            c"Kv".as_ptr(),
            argv.as_mut_ptr(),
            argv.len(),
        );
        if reply.is_null() {
            return KCall::Unexpected;
        }
        let reply_type = kind(reply);
        if reply_type == raw::REDISMODULE_REPLY_PROMISE as i32 {
            abort(reply, std::ptr::null_mut());
        }
        free(reply);
        if reply_type == raw::REDISMODULE_REPLY_NULL as i32 {
            KCall::Denied
        } else {
            KCall::Unexpected
        }
    }
}

fn call_wait_k(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let mut args = args.into_iter().skip(1);
    let key = args.next_arg()?;
    args.done()?;
    match native_call_wait_k(ctx, &key) {
        KCall::Unsupported => Ok(RedisValue::SimpleStringStatic("unsupported")),
        KCall::Denied => Ok(RedisValue::NullArray),
        KCall::Unexpected => Err(RedisError::Str("ERR module call unexpectedly blocked")),
    }
}

fn init(ctx: &RegistrationContext<'_>, args: &[RedisString]) -> Status {
    if args.iter().any(|arg| arg.as_slice() == b"fail-load-k") {
        match native_call_wait_k(ctx, &ctx.create_string("keyblock:load-k")) {
            KCall::Denied => ctx.log_notice("keyblock: load K call denied without a waiter"),
            KCall::Unsupported => ctx.log_notice("keyblock: load K call unsupported"),
            // Retain the image if the regression ever creates a native waiter.
            KCall::Unexpected => return Status::Ok,
        }
        return Status::Err;
    }
    if args.iter().any(|arg| arg.as_slice() == b"yield-unload") {
        UNLOAD_TEST.store(true, Ordering::SeqCst);
    }
    if args.iter().any(|arg| arg.as_slice() == b"fail-load-yield") {
        return if lifecycle_probe(ctx, "load") {
            Status::Err
        } else {
            Status::Ok
        };
    }
    Status::Ok
}

fn lifecycle_probe(ctx: &EventContext, phase: &str) -> bool {
    LOAD_ATTEMPT.store(false, Ordering::SeqCst);
    LOAD_TEST.store(true, Ordering::SeqCst);
    ctx.log_notice(&format!(
        "keyblock: waiting for a real client during {phase}"
    ));
    let started = std::time::Instant::now();
    while !LOAD_ATTEMPT.load(Ordering::SeqCst)
        && started.elapsed() < std::time::Duration::from_secs(3)
    {
        if ctx.yield_now(YieldMode::Clients, None).is_err() {
            break;
        }
        std::thread::yield_now();
    }
    LOAD_TEST.store(false, Ordering::SeqCst);
    if LOAD_ATTEMPT.load(Ordering::SeqCst) {
        ctx.log_notice(&format!(
            "keyblock: real client refused while {phase}ing; live={} drops={}",
            LIVE.load(Ordering::SeqCst),
            DROPS.load(Ordering::SeqCst)
        ));
    }
    LIVE.load(Ordering::SeqCst) == 0
}

fn deinit(ctx: &EventContext) -> Status {
    if !UNLOAD_TEST.load(Ordering::SeqCst) || lifecycle_probe(ctx, "unload") {
        Status::Ok
    } else {
        Status::Err
    }
}

// Minimal native control for yielded failed-load command-cache diagnostics.
// This does not construct a waiter or call any key-blocking API.
fn load_control(_: &Context, _: Vec<RedisString>) -> RedisResult {
    LOAD_ATTEMPT.store(true, Ordering::SeqCst);
    Ok(RedisValue::SimpleStringStatic("OK"))
}

fn ready_outside(ctx: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok(RedisValue::Bool(ctx.blocked_client_ready_key()?.is_some()))
}

fn writer_outside(ctx: &Context, _: Vec<RedisString>) -> RedisResult {
    ctx.key_blocking_reply()?;
    Ok(RedisValue::SimpleStringStatic("OK"))
}

fn stats(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok(vec![
        LIVE.load(Ordering::SeqCst),
        DROPS.load(Ordering::SeqCst),
        READY.load(Ordering::SeqCst),
        TIMEOUTS.load(Ordering::SeqCst),
        i64::from(DELETE_FLAG.load(Ordering::SeqCst)),
        i64::from(SECOND_REJECTED.load(Ordering::SeqCst)),
        i64::from(WRITE_REFUSED.load(Ordering::SeqCst)),
        FORWARD_REFUSALS.load(Ordering::SeqCst),
    ]
    .into())
}

fn inner(ctx: &Context, _: Vec<RedisString>) -> RedisResult {
    ctx.reply(Ok(RedisValue::Integer(31)));
    Ok(RedisValue::NoReply)
}

redis_module! {
    name: "key_blocking",
    version: 1,
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [],
    init: init,
    deinit: deinit,
    commands: [
        redis_command!("keyblock.wait", wait)
            .flags(if unsafe { raw::RedisModule_Yield }.is_some() {
                CommandFlags::READ_ONLY | CommandFlags::ALLOW_BUSY
            } else {
                CommandFlags::READ_ONLY
            })
            .keys(KeyRange::new(4).last(-1)),
        redis_command!("keyblock.load_control", load_control)
            .flags(if unsafe { raw::RedisModule_Yield }.is_some() {
                CommandFlags::READ_ONLY | CommandFlags::ALLOW_BUSY
            } else {
                CommandFlags::READ_ONLY
            }),
        ["keyblock.double_key", double_key, "readonly", 4, -1, 1, ""],
        ["keyblock.plain_then_key", plain_then_key, "readonly", 4, -1, 1, ""],
        ["keyblock.key_then_plain", key_then_plain, "readonly", 4, -1, 1, ""],
        ["keyblock.signal", signal, "readonly", 1, 1, 1, ""],
        ["keyblock.call_wait", call_wait, "readonly", 1, 1, 1, ""],
        ["keyblock.call_wait_k", call_wait_k, "readonly", 1, 1, 1, ""],
        ["keyblock.ready_outside", ready_outside, "readonly", 0, 0, 0, ""],
        ["keyblock.writer_outside", writer_outside, "readonly", 0, 0, 0, ""],
        ["keyblock.stats", stats, "readonly", 0, 0, 0, ""],
        ["keyblock.inner", inner, "readonly", 0, 0, 0, ""],
    ],
}
