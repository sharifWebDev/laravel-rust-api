use laravel::model::Relation;
use crate::models::{Role, User};

/// True when any of the user's roles grants `permission`.
///
/// Permissions are read from the database on every check - never from the token - so a
/// role change or a disabled account takes effect on the very next request.
pub async fn has_permission(user: &User, permission: &str) -> laravel::Result<bool> {
    let user = User::query()
        .with(User::roles.with(Role::permissions))
        .find_or_fail(user.id)
        .await?;

    Ok(user
        .roles
        .iter()
        .any(|role| role.permissions.iter().any(|granted| granted.name == permission)))
}
