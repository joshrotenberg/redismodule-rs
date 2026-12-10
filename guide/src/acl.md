# ACL and authentication

Redis ACLs decide which users may run which commands on which keys and
channels. A module takes part by labeling its commands, checking
permissions itself where needed, and optionally managing users and
authentication.

## Command categories

Every command can carry ACL categories, so `ACL SETUSER` rules such as
`+@read` include or exclude it. A module can also declare categories of its
own in `redis_module!`'s `acl_categories`. Declaring them needs Redis 7.4
and assigning categories to commands needs 7.2. From
[examples/acl.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/acl.rs):

```rust,ignore
{{#include ../../examples/acl.rs:module}}
```

[Commands](commands.md#acl-categories) covers how categories attach to
commands, including on older servers.

## Checking permissions

A command that acts for a user it did not get from the client, or that
touches keys its key specs do not declare, can check the user's ACL
itself:

| Method | Checks |
|---|---|
| `acl_check_key_permission(&user, &key, &AclPermissions)` | Access to a key. `AclPermissions` has `ACCESS`, `INSERT`, `DELETE` and `UPDATE`. |
| `acl_check_command_permission(&user, &command_and_args)` | Running a command with its arguments (Redis 7.0). |
| `acl_check_channel_permission(&user, &channel, AclChannelPermissions)` | Pub/Sub access: `PUBLISH`, `SUBSCRIBE`, `PATTERN`, `UNSUBSCRIBE`. |

Each returns `Ok(())` when allowed and an error when not:

```rust,ignore
{{#include ../../examples/acl.rs:checks}}
```

These check rules, not whether the account is enabled. A user marked `off`
can still pass.

`ctx.get_current_user()` returns the calling user's name as
`Option<RedisString>`. Redis 6.0 cannot report it and returns `None`.
`ctx.acl_add_log_entry(&user, &object, AclLogReason)` records a denial in
`ACL LOG` (Redis 7.2).

To run a command with the calling user's permissions, call it with
`CallOptionsBuilder::new().verify_acl()`; see [Calling commands](calling.md).

## Module users

A module can create ACL users of its own and attach them to clients:

- `ctx.create_module_user(name)` returns a `ModuleUserHandle`. The user
  starts disabled.
- `ctx.set_module_user_acl(&handle, rule)` applies one ACL rule.
  `set_module_user_acl_string` applies a complete rule string at once and
  needs Redis 7.4.
- `ctx.authenticate_client_with_user(&handle, on_changed)` and
  `ctx.authenticate_client_with_acl_user(name, on_changed)` attach an
  identity to the current client. `on_changed` is an optional callback for
  when the identity goes away. These check no password, so authorize the
  caller first.
- `ctx.remove_module_user(&handle)` removes the user and disconnects its
  clients. `ctx.drain_client_identities()` revokes every identity the
  module attached.

User creation and attachment work only after the module has loaded, so do
them from a command. From
[examples/auth_callbacks.rs](https://github.com/joshrotenberg/redismodule-rs/blob/master/examples/auth_callbacks.rs):

```rust,ignore
{{#include ../../examples/auth_callbacks.rs:prepare}}
```

Keep the handles. Dropping the last one does not remove the user, and the
module cannot unload while users or identities it created remain. Drain
them from a command before `MODULE UNLOAD`:

```rust,ignore
{{#include ../../examples/auth_callbacks.rs:drain}}
```

## Authentication callbacks

An authentication callback lets the module decide `AUTH` and `HELLO AUTH`
attempts. Declare it with `auth:` in `redis_module!`, after `init`, `deinit`
and `info` and before `commands`:

```rust,ignore
{{#include ../../examples/auth_callbacks.rs:module}}
```

The handler takes `(&AuthContext, AuthRequest)` and returns an
`AuthDecision`:

```rust,ignore
fn authenticate(ctx: &AuthContext<'_>, request: AuthRequest<'_>) -> AuthDecision {
    if request.username() != b"service" {
        return AuthDecision::NotHandled;
    }
    if request.password().as_bytes() != b"example-only-password" {
        return AuthDecision::Deny(PublicAuthError::default());
    }
    let user = { USERS.lock(ctx).as_ref().cloned() };
    match user {
        Some(user) => AuthDecision::Accept(AuthTarget::module_user(user)),
        None => AuthDecision::Deny(PublicAuthError::new("Identity is not configured")),
    }
}
```

- `Accept(AuthTarget::module_user(handle))` attaches a module user, and
  `AuthTarget::acl_user` an existing ACL account.
- `Deny(PublicAuthError::default())` sends Redis's `WRONGPASS` error.
  `PublicAuthError::new` replaces the text after the `WRONGPASS` code.
- `NotHandled` passes the attempt to the next module, and finally to
  Redis's own password check.

A failure inside the handler, such as missing configuration, should deny.
`AuthContext` gives only the client ID and a lock proof for
`RedisGILGuard` state. It cannot call commands or reply. Authentication
callbacks need Redis 7.2 at runtime, whatever the floor; on an older server
the module fails to load.

[Module users and client identities](https://github.com/joshrotenberg/redismodule-rs/blob/master/docs/AUTHENTICATION.md)
describes the safety checks around these APIs in full.
