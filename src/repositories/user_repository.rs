use laravel::hash::Password;
use laravel::model::{Relation, create, update};
use laravel::pagination::Paginator;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Role, User};

pub struct UserRepository;

impl UserRepository {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<User>> {
        User::query()
            .with(User::roles.with(Role::permissions))
            .order_by(User::created_at.asc())
            .order_by(User::id.asc())
            .paginate(per_page)
            .await
    }

    /// The user with roles and their permissions eager-loaded; 404s when missing.
    pub async fn find_with_access(id: Uuid) -> laravel::Result<User> {
        User::query().with(User::roles.with(Role::permissions)).find_or_fail(id).await
    }

    pub async fn find(id: Uuid) -> laravel::Result<Option<User>> {
        User::find(id).await
    }

    pub async fn find_by_email(email: &str) -> laravel::Result<Option<User>> {
        User::first_where(User::email.eq(email)).await
    }

    /// The password is hashed by the framework as it is written.
    pub async fn create(full_name: &str, email: &str, password: &Password) -> laravel::Result<User> {
        create!(User { full_name: full_name, email: email, password: password }).await
    }

    pub async fn update_profile(id: Uuid, full_name: &str, email: &str, is_active: bool, is_locked: bool) -> laravel::Result<()> {
        update!(User::query().filter(User::id.eq(id)) {
            full_name: full_name,
            email: email,
            is_active: is_active,
            is_locked: is_locked,
        })
        .await?;
        Ok(())
    }

    pub async fn set_password(id: Uuid, password: &Password) -> laravel::Result<()> {
        update!(User::query().filter(User::id.eq(id)) { password: password }).await?;
        Ok(())
    }

    pub async fn delete(user: User) -> laravel::Result<()> {
        user.delete().await?;
        Ok(())
    }

    // --- Brute-force bookkeeping -------------------------------------------------------

    /// One atomic `UPDATE ... SET n = n + 1`, so concurrent guesses can't race past the limit.
    pub async fn increment_failed_logins(id: Uuid) -> laravel::Result<()> {
        update!(User::query().filter(User::id.eq(id)) { failed_login_attempts += 1 }).await?;
        Ok(())
    }

    pub async fn failed_login_attempts(id: Uuid) -> laravel::Result<i32> {
        Ok(User::find_or_fail(id).await?.failed_login_attempts)
    }

    pub async fn lock_until(id: Uuid, until: impl Into<Timestamp>) -> laravel::Result<()> {
        let until: Timestamp = until.into();
        update!(User::query().filter(User::id.eq(id)) { locked_until: until }).await?;
        Ok(())
    }

    pub async fn reset_failed_logins(id: Uuid) -> laravel::Result<()> {
        update!(User::query().filter(User::id.eq(id)) {
            failed_login_attempts: 0,
            locked_until: None::<Timestamp>,
        })
        .await?;
        Ok(())
    }

    // --- Role assignment ---------------------------------------------------------------

    pub async fn attach_role(user: &User, role: &Role) -> laravel::Result<()> {
        user.roles().attach(role).await?;
        Ok(())
    }

    pub async fn attach_roles(user: &User, role_ids: &Vec<Uuid>) -> laravel::Result<()> {
        user.roles().attach(role_ids).await?;
        Ok(())
    }

    /// Replaces the user's roles with exactly `role_ids`.
    pub async fn sync_roles(user: &User, role_ids: &Vec<Uuid>) -> laravel::Result<()> {
        user.roles().sync(role_ids).await?;
        Ok(())
    }
}
