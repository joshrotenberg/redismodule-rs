use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicI64},
};

use lazy_static::lazy_static;
use redis_module::{
    ConfigurationValue, Context, RedisError, RedisGILGuard, RedisResult, RedisString, RedisValue,
    Status,
    configuration::{ConfigurationContext, ConfigurationFlags},
    enum_configuration, redis_module,
};

// ANCHOR: storage
enum_configuration! {
    enum EnumConfiguration {
        Val1 = 1,
        Val2 = 2,
    }
}

lazy_static! {
    static ref NUM_OF_CONFIGURATION_CHANGES: RedisGILGuard<i64> = RedisGILGuard::default();
    static ref CONFIGURATION_I64: RedisGILGuard<i64> = RedisGILGuard::default();
    static ref CONFIGURATION_ATOMIC_I64: AtomicI64 = AtomicI64::new(1);
    static ref CONFIGURATION_MEMORY: AtomicI64 = AtomicI64::new(1024);
    static ref CONFIGURATION_BYTES: RedisGILGuard<Vec<u8>> = RedisGILGuard::new(Vec::new());
    static ref CONFIGURATION_STRING: RedisGILGuard<String> = RedisGILGuard::new("default".into());
    static ref CONFIGURATION_MUTEX_STRING: Mutex<String> = Mutex::new("default".into());
    static ref CONFIGURATION_ATOMIC_BOOL: AtomicBool = AtomicBool::default();
    static ref CONFIGURATION_BOOL: RedisGILGuard<bool> = RedisGILGuard::default();
    static ref CONFIGURATION_ENUM: RedisGILGuard<EnumConfiguration> =
        RedisGILGuard::new(EnumConfiguration::Val1);
    static ref CONFIGURATION_MUTEX_ENUM: Mutex<EnumConfiguration> =
        Mutex::new(EnumConfiguration::Val1);
}
// ANCHOR_END: storage

fn on_configuration_changed<G, T: ConfigurationValue<G>>(
    config_ctx: &ConfigurationContext,
    _name: &str,
    _val: &'static T,
) {
    let mut val = NUM_OF_CONFIGURATION_CHANGES.lock(config_ctx);
    *val += 1
}

fn num_changes(ctx: &Context, _: Vec<RedisString>) -> RedisResult {
    let val = NUM_OF_CONFIGURATION_CHANGES.lock(ctx);
    Ok(RedisValue::Integer(*val))
}

/// Diagnostic: poison an existing mutex without replacing its stored value.
fn poison(_: &Context, args: Vec<RedisString>) -> RedisResult {
    match args.get(1).ok_or(RedisError::WrongArity)?.try_as_str()? {
        "string" => {
            let _guard = CONFIGURATION_MUTEX_STRING.lock().unwrap();
            panic!("configuration mutex string poison probe");
        }
        "enum" => {
            let _guard = CONFIGURATION_MUTEX_ENUM.lock().unwrap();
            panic!("configuration mutex enum poison probe");
        }
        _ => Err(RedisError::Str("ERR expected string or enum")),
    }
}

/// Runs after the configuration values are applied, so it sees the loaded value.
// ANCHOR: init
fn init(ctx: &redis_module::RegistrationContext<'_>, _: &[RedisString]) -> Status {
    let value = *CONFIGURATION_I64.lock(ctx);
    ctx.log_notice(&format!("configuration init: i64 is {value}"));
    Status::Ok
}
// ANCHOR_END: init

//////////////////////////////////////////////////////

redis_module! {
    name: "configuration",
    version: 1,
    allocator: (redis_module::alloc::RedisAlloc, redis_module::alloc::RedisAlloc),
    data_types: [],
    init: init,
    commands: [
        ["configuration.num_changes", num_changes, "", 0, 0, 0, ""],
        ["configuration.poison", poison, "", 0, 0, 0, ""],
    ],
    // ANCHOR: configurations
    configurations: [
        i64: [
            ["i64", &*CONFIGURATION_I64, 10, 0, 1000, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
            ["atomic_i64", &*CONFIGURATION_ATOMIC_I64, 10, 0, 1000, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
            // Takes units, such as 8mb, in CONFIG SET and in module arguments.
            ["memory", &*CONFIGURATION_MEMORY, 1024, 1024, 8 << 20, ConfigurationFlags::MEMORY, None],
        ],
        string: [
            ["bytes", &*CONFIGURATION_BYTES, "default", ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed::<RedisString, _>))],
            ["string", &*CONFIGURATION_STRING, "default", ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed::<String, _>))],
            ["mutex_string", &*CONFIGURATION_MUTEX_STRING, "default", ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed::<String, _>))],
        ],
        bool: [
            ["atomic_bool", &*CONFIGURATION_ATOMIC_BOOL, true, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
            ["bool", &*CONFIGURATION_BOOL, true, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
        ],
        enum: [
            ["enum", &*CONFIGURATION_ENUM, EnumConfiguration::Val1, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
            ["enum_mutex", &*CONFIGURATION_MUTEX_ENUM, EnumConfiguration::Val1, ConfigurationFlags::DEFAULT, Some(Box::new(on_configuration_changed))],
        ],
        module_args_as_configuration: true,
        module_config_get: "configuration.config_get",
        module_config_set: "configuration.config_set",
    ]
    // ANCHOR_END: configurations
}
