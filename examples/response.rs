use redis_module::{
    CallOptionResp, CallOptionsBuilder, CallResult, Context, NextArg, RedisError, RedisResult,
    RedisString, RedisValue, redis_module, redisvalue::RedisValueKey,
};
use std::collections::{BTreeMap, BTreeSet};

// ANCHOR: mget
fn map_mget(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() < 2 {
        return Err(RedisError::WrongArity);
    }

    let mut args = args.into_iter().skip(1);
    let key_name = args.next_arg()?;

    let fields: Vec<RedisString> = args.collect();

    let key = ctx.open_key(&key_name);
    let values = key.hash_get_multi(&fields)?;
    let res = match values {
        None => RedisValue::Null,
        Some(values) => {
            let mut map: BTreeMap<RedisValueKey, RedisValue> = BTreeMap::new();
            for (field, value) in values.into_iter() {
                map.insert(
                    RedisValueKey::BulkRedisString(field),
                    RedisValue::BulkRedisString(value),
                );
            }
            RedisValue::OrderedMap(map)
        }
    };

    Ok(res)
}
// ANCHOR_END: mget

fn map_unique(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() < 2 {
        return Err(RedisError::WrongArity);
    }

    let mut args = args.into_iter().skip(1);
    let key_name = args.next_arg()?;

    let fields: Vec<RedisString> = args.collect();

    let key = ctx.open_key(&key_name);
    let values = key.hash_get_multi(&fields)?;
    let res = match values {
        None => RedisValue::Null,
        Some(values) => {
            let mut set: BTreeSet<RedisValueKey> = BTreeSet::new();
            for (_, value) in values.into_iter() {
                set.insert(RedisValueKey::BulkRedisString(value));
            }
            RedisValue::OrderedSet(set)
        }
    };

    Ok(res)
}

/// `map.hget key field`: one field through [`RedisKey::hash_get_by_string`], which takes the
/// field as the `RedisString` it already is instead of copying it into a C string.
// ANCHOR: hget
fn map_hget(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() != 3 {
        return Err(RedisError::WrongArity);
    }

    let mut args = args.into_iter().skip(1);
    let key_name = args.next_arg()?;
    let field = args.next_arg()?;

    let key = ctx.open_key(&key_name);
    Ok(match key.hash_get_by_string(&field)? {
        None => RedisValue::Null,
        Some(value) => RedisValue::BulkRedisString(value),
    })
}
// ANCHOR_END: hget

/// `map.hget_writable key field`: the same lookup through a writable handle
/// ([`RedisKeyWritable::hash_get_by_string`]).
fn map_hget_writable(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() != 3 {
        return Err(RedisError::WrongArity);
    }

    let mut args = args.into_iter().skip(1);
    let key_name = args.next_arg()?;
    let field = args.next_arg()?;

    let key = ctx.open_key_writable(&key_name);
    Ok(match key.hash_get_by_string(&field)? {
        None => RedisValue::Null,
        Some(value) => RedisValue::BulkRedisString(value),
    })
}

/// `map.ordered`: a map whose keys reply in the order they were added.
// ANCHOR: ordered
fn map_ordered(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok(RedisValue::InsertionOrderedMap(
        [("zebra", 1), ("apple", 2), ("mango", 3)]
            .into_iter()
            .map(|(key, value)| (key.to_owned().into(), RedisValue::Integer(value)))
            .collect(),
    ))
}
// ANCHOR_END: ordered

/// `map.simple_keys`: a map with a simple-string key and a bulk-string key.
fn map_simple_keys(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok(RedisValue::InsertionOrderedMap(vec![
        (
            RedisValueKey::SimpleString("a".to_owned()),
            RedisValue::Integer(1),
        ),
        (
            RedisValueKey::String("b".to_owned()),
            RedisValue::Integer(2),
        ),
    ]))
}

/// `map.forward_simple_keys`: calls `map.simple_keys` with RESP3 replies and
/// replies with the converted value, which keeps each key's type.
fn map_forward_simple_keys(ctx: &Context, _: Vec<RedisString>) -> RedisResult {
    let options = CallOptionsBuilder::new()
        .resp(CallOptionResp::Resp3)
        .build();
    let reply: CallResult = ctx.call_ext("map.simple_keys", &options, &[] as &[&[u8]]);
    let reply = reply.map_err(RedisError::from)?;
    // A map converts to a hash map, so order the keys for a stable reply.
    let RedisValue::Map(map) = RedisValue::from(&reply) else {
        return Err(RedisError::Str("ERR expected a map"));
    };
    let mut entries: Vec<_> = map.into_iter().collect();
    entries.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(RedisValue::InsertionOrderedMap(entries))
}

/// `errors.in_array`: an array holding an error with a computed message.
// ANCHOR: errors_in_array
fn errors_in_array(_: &Context, _: Vec<RedisString>) -> RedisResult {
    let failed = 2;
    Ok(RedisValue::Array(vec![
        RedisValue::Integer(1),
        RedisValue::Error(format!("ERR item {failed} failed")),
        RedisValue::BulkString("three".to_owned()),
    ]))
}
// ANCHOR_END: errors_in_array

//////////////////////////////////////////////////////

redis_module! {
    name: "response",
    version: 1,
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [],
    commands: [
        ["map.mget", map_mget, "readonly", 1, 1, 1, ""],
        ["map.unique", map_unique, "readonly", 1, 1, 1, ""],
        ["map.hget", map_hget, "readonly", 1, 1, 1, ""],
        ["map.hget_writable", map_hget_writable, "write", 1, 1, 1, ""],
        ["map.ordered", map_ordered, "readonly", 0, 0, 0, ""],
        ["errors.in_array", errors_in_array, "readonly", 0, 0, 0, ""],
        ["map.simple_keys", map_simple_keys, "readonly", 0, 0, 0, ""],
        ["map.forward_simple_keys", map_forward_simple_keys, "readonly", 0, 0, 0, ""],
    ],
}
