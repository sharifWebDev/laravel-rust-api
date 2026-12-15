use laravel::db;
use laravel::db::seeder;
use laravel::model::create;

use crate::config::security::Security;
use crate::models::{Permission, Role, User, permission, role};

const DEFAULT_ADMIN_PASSWORD: &str = "Admin@12345";

/// Idempotent bootstrap of baseline permissions, roles and one administrator.
/// Run deliberately: `cargo run -- db:seed`.
#[seeder(default, without_events)]
pub async fn rbac() -> laravel::Result<()> {
    let security = laravel::config().section::<Security>().clone();

    if laravel::config().app.env.is_production() && security.seed_admin_password == DEFAULT_ADMIN_PASSWORD {
        laravel::abort!(500, "Refusing to seed an administrator with the default password in production; set SEED_ADMIN_PASSWORD.");
    }

    db::transaction(async |_| {
        let mut permission_ids = Vec::new();
        for name in permission::ALL {
            let id = match Permission::first_where(Permission::name.eq(name)).await? {
                Some(existing) => existing.id,
                None => {
                    let (resource, action) = name.split_once(':').unwrap_or((name, ""));
                    let description = format!("Permission to {action} {resource}");
                    create!(Permission { name: name, description: &description }).await?.id
                }
            };
            permission_ids.push(id);
        }

        // Least privilege: ROLE_ADMIN gets everything; ROLE_USER gets nothing beyond
        // authenticating and reading its own profile (GET /auth/me).
        let admin = match Role::first_where(Role::name.eq(role::ADMIN)).await? {
            Some(existing) => existing,
            None => create!(Role { name: role::ADMIN, description: "Full system access" }).await?,
        };
        admin.permissions().sync(&permission_ids).await?;

        if Role::first_where(Role::name.eq(role::USER)).await?.is_none() {
            create!(Role { name: role::USER, description: "Standard authenticated user" }).await?;
        }

        let email = security.seed_admin_email.to_lowercase();
        if User::first_where(User::email.eq(&email)).await?.is_none() {
            let user = create!(User {
                full_name: "System Administrator",
                email: &email,
                password: &security.seed_admin_password,
            })
            .await?;
            user.roles().attach(&admin).await?;
        }

        Ok(())
    })
    .await
}
