use laravel::db;
use laravel::db::seeder;
use laravel::hash::Password;

use crate::config::security::Security;
use crate::models::{permission, role};
use crate::repositories::{PermissionRepository, RoleRepository, UserRepository};

const DEFAULT_ADMIN_PASSWORD: &str = "Admin@12345";

/// Idempotent bootstrap of baseline permissions, roles and one administrator.
/// Run deliberately: `cargo run -- db:seed`.
#[seeder(default, without_events)]
pub async fn rbac() -> laravel::Result<()> {
    let config = laravel::config();
    let security = config.section::<Security>().clone();

    if config.app.env.is_production() && security.seed_admin_password == DEFAULT_ADMIN_PASSWORD {
        laravel::abort!(500, "Refusing to seed an administrator with the default password in production; set SEED_ADMIN_PASSWORD.");
    }

    db::transaction(async |_| {
        let mut permission_ids = Vec::new();
        for name in permission::ALL {
            let id = match PermissionRepository::find_by_name(name).await? {
                Some(existing) => existing.id,
                None => {
                    let (resource, action) = name.split_once(':').unwrap_or((name, ""));
                    PermissionRepository::create(name, &format!("Permission to {action} {resource}")).await?.id
                }
            };
            permission_ids.push(id);
        }

        // Least privilege: ROLE_ADMIN gets everything; ROLE_USER gets nothing beyond
        // authenticating and reading its own profile (GET /auth/me).
        let admin = match RoleRepository::find_by_name(role::ADMIN).await? {
            Some(existing) => existing,
            None => RoleRepository::create(role::ADMIN, "Full system access").await?,
        };
        RoleRepository::sync_permissions(&admin, &permission_ids).await?;

        if RoleRepository::find_by_name(role::USER).await?.is_none() {
            RoleRepository::create(role::USER, "Standard authenticated user").await?;
        }

        let email = security.seed_admin_email.to_lowercase();
        if UserRepository::find_by_email(&email).await?.is_none() {
            let password = Password::from(security.seed_admin_password.clone());
            let user = UserRepository::create("System Administrator", &email, &password).await?;
            UserRepository::attach_role(&user, &admin).await?;
        }

        Ok(())
    })
    .await
}
