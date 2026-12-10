//! Fluent and legacy command definitions may share the same module.
use redis_module::{
    CommandBuilder, CommandFlags, Context, KeyRange, RedisError, RedisResult, RedisString,
    RedisValue, Status, redis_command, redis_module,
};

fn callback(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok("PONG".into())
}
fn invoke(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok("PONG".into())
}

fn ping(_: &Context, _: Vec<RedisString>) -> RedisResult {
    Ok("PONG".into())
}

// The regression fixture checks capability directly, by API presence rather
// than by server version, as the SDK does when it registers ACL categories
// (Redis 7.4+).
fn custom_acl_supported(_: &Context, _: Vec<RedisString>) -> RedisResult {
    // SAFETY: Redis initialized this module's API table before invoking a command.
    let supported = unsafe { redis_module::raw::RedisModule_AddACLCategory }.is_some();
    Ok(i64::from(supported).into())
}

fn get(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    let key = args.get(1).ok_or(RedisError::WrongArity)?;
    ctx.call("GET", &[key])
}

// ANCHOR: keys_fn
fn keys(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if ctx.is_keys_position_request() {
        for position in (1..args.len()).step_by(2) {
            ctx.key_at_pos(position as i32)?;
        }
        return Ok(RedisValue::NoReply);
    }
    Ok(args.iter().skip(1).step_by(2).collect::<Vec<_>>().into())
}
// ANCHOR_END: keys_fn

fn panic_command(_: &Context, _: Vec<RedisString>) -> RedisResult {
    panic!("builder command panicked");
}

fn init(ctx: &redis_module::RegistrationContext<'_>, args: &[RedisString]) -> Status {
    // Declared custom categories are optional on servers without AddACLCategory;
    // the built-in read category remains mandatory on every supported server.
    if let Err(error) = redis_command!("builder.init_acl", ping)
        .acl_categories("read")
        .optional_acl_categories("builder_custom builder_second")
        .register(ctx)
    {
        ctx.log_warning(&error.to_string());
        return Status::Err;
    }
    let Some(mode) = args.first() else {
        return Status::Ok;
    };
    let command = redis_command!("builder.invalid", ping);
    let command =
        match mode.try_as_str().unwrap() {
            "key-zero" => command.key(0),
            "key-negative" => command.key(-1),
            "step-zero" => command.keys(KeyRange::new(1).last(-1).step(0)),
            "step-negative" => command.keys(KeyRange::new(1).last(-1).step(-2)),
            "last-before-first" => command.keys(KeyRange::new(3).last(2)),
            "last-zero" => command.keys(KeyRange::new(1).last(0)),
            "unknown-flags" => command.flags(CommandFlags::from_bits_retain(1 << 31)),
            "required-acl" => command.acl_categories("nonexistent_builder_category"),
            "required-custom-acl" => command.acl_categories("builder_custom"),
            "optional-empty" => command.optional_acl_categories(""),
            "nul-acl" => command.acl_categories("read\0write"),
            "empty-name" => redis_command!("", ping),
            "nul-name" => redis_command!("builder\0invalid", ping),
            "duplicate" => redis_command!("builder.ping", ping),
            "arity-zero" => command.arity(0),
            "subcommand-on-command" => command.subcommand(redis_command!("child", ping)),
            "container-keys" => CommandBuilder::container("builder.container").key(1),
            "container-arity-one" => CommandBuilder::container("builder.container").arity(1),
            "container-arity-minus-one" => CommandBuilder::container("builder.container").arity(-1),
            "nested-container" => CommandBuilder::container("builder.container")
                .subcommand(CommandBuilder::container("inner")),
            "nested-subcommand" => CommandBuilder::container("builder.container").subcommand(
                redis_command!("child", ping).subcommand(redis_command!("grandchild", ping)),
            ),
            "subcommand-pipe" => CommandBuilder::container("builder.container")
                .subcommand(redis_command!("a|b", ping)),
            "subcommand-empty" => {
                CommandBuilder::container("builder.container").subcommand(redis_command!("", ping))
            }
            "subcommand-duplicate" => CommandBuilder::container("builder.container")
                .subcommand(redis_command!("child", ping))
                .subcommand(redis_command!("CHILD", ping)),
            "subcommand-key-range" => CommandBuilder::container("builder.container")
                .subcommand(redis_command!("child", ping).key(0)),
            "subcommand-arity-one" => CommandBuilder::container("builder.container")
                .subcommand(redis_command!("child", ping).arity(1)),
            "container-empty" => CommandBuilder::container("builder.container"),
            "tip-space" => command.tip("two tips"),
            "key-spec-step-zero" => command.key_spec(redis_module::commands::KeySpec::new(
                None,
                redis_module::commands::KeySpecFlags::READ_ONLY,
                redis_module::commands::BeginSearch::new_index(1),
                redis_module::commands::FindKeys::new_range(0, 0, 0),
            )),
            "key-spec-limit-fixed-last" => command.key_spec(redis_module::commands::KeySpec::new(
                None,
                redis_module::commands::KeySpecFlags::READ_ONLY,
                redis_module::commands::BeginSearch::new_index(1),
                redis_module::commands::FindKeys::new_range(-2, 1, 1),
            )),
            "key-spec-index-zero" => command.key_spec(redis_module::commands::KeySpec::new(
                None,
                redis_module::commands::KeySpecFlags::READ_ONLY,
                redis_module::commands::BeginSearch::new_index(0),
                redis_module::commands::FindKeys::new_range(0, 1, 0),
            )),
            "key-spec-nul" => command.key_spec(redis_module::commands::KeySpec::new(
                Some("notes\0".to_owned()),
                redis_module::commands::KeySpecFlags::READ_ONLY,
                redis_module::commands::BeginSearch::new_index(1),
                redis_module::commands::FindKeys::new_range(0, 1, 0),
            )),
            "container-key-spec" => CommandBuilder::container("builder.container")
                .key_spec(redis_module::commands::KeySpec::new(
                    None,
                    redis_module::commands::KeySpecFlags::READ_ONLY,
                    redis_module::commands::BeginSearch::new_index(1),
                    redis_module::commands::FindKeys::new_range(0, 1, 0),
                ))
                .subcommand(redis_command!("child", ping)),
            "key-spec-invalid" => command.key_spec(redis_module::commands::KeySpec::new(
                None,
                redis_module::commands::KeySpecFlags::empty(),
                redis_module::commands::BeginSearch::new_index(1),
                redis_module::commands::FindKeys::new_range(0, 1, 0),
            )),
            "container-name" => CommandBuilder::container("builder|container")
                .subcommand(redis_command!("child", ping)),
            "subcommand-name" => CommandBuilder::container("builder.container")
                .subcommand(redis_command!("child name", ping)),
            "container-acl" => CommandBuilder::container("builder.container")
                .acl_categories("read")
                .subcommand(redis_command!("child", ping)),
            "container-optional-acl" => CommandBuilder::container("builder.container")
                .optional_acl_categories("read")
                .subcommand(redis_command!("child", ping)),
            _ => return Status::Err,
        };
    match command.register(ctx) {
        Ok(()) => Status::Ok,
        Err(error) => {
            ctx.log_warning(&format!("builder load rejected: {error}"));
            Status::Err
        }
    }
}

redis_module! {
    name: "command_builder",
    version: 1,
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [],
    acl_categories: ["builder_custom", "builder_second", "read",],
    init: init,
    commands: [
        ["builder.legacy", ping, "readonly fast", 0, 0, 0, ""],
        ["builder.legacy_callback", callback, "", 0, 0, 0, ""],
        ["builder.legacy_keyless", ping, "", 0, -1, 0, ""],
        redis_command!("builder.callback", callback),
        redis_command!("builder.invoke", invoke),
        redis_command!("builder.ping", ping).read_only().fast(),
        redis_command!("builder.custom_supported", custom_acl_supported).read_only(),
        // ANCHOR: builder
        redis_command!("builder.get", get)
            .flags(CommandFlags::READ_ONLY | CommandFlags::DENY_SCRIPT)
            .fast().key(1),
        redis_command!("builder.keys", keys)
            .read_only().keys(KeyRange::new(1).last(-1).step(2)),
        // ANCHOR_END: builder
        ["builder.legacy_after", ping, "readonly", 0, 0, 0, ""],
        ["builder.legacy_acl", ping, "", 0, 0, 0, AclCategory::Read, "nonexistent_builder_category"],
        [&b"builder.binary_\xff"[..], ping, "readonly", 0, 0, 0, ""],
        // ANCHOR: dynamic
        redis_command!("builder.dynamic", keys).flags(CommandFlags::GETKEYS_API),
        // ANCHOR_END: dynamic
        redis_command!("builder.acl", ping).read_only()
            .acl_categories(redis_module::AclCategory::Read)
            .optional_acl_categories("nonexistent_builder_category"),
        redis_command!("builder.optional", ping)
            .optional_acl_categories("nonexistent_builder_category"),
        ["builder.legacy_custom", ping, "", 0, 0, 0, AclCategory::Read, "builder_custom"],
        redis_command!("builder.custom", ping)
            .acl_categories("read")
            .optional_acl_categories("BuIlDeR_CuStOm read"),
        redis_command!("builder.only_custom", ping)
            .optional_acl_categories("builder_second"),
        redis_command!("builder.optional_read", ping)
            .optional_acl_categories("read builder_custom"),
        redis_command!("builder.mixed_invalid", ping)
            .acl_categories("read")
            .optional_acl_categories("builder_custom nonexistent_builder_category"),
        redis_command!("builder.panic", panic_command),
    ],
}
