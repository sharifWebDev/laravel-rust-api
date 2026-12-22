use laravel::db;
use laravel::hash::Password;
use laravel::pagination::Paginator;
use laravel::str::Uuid;

use crate::errors::ApiError;
use crate::models::User;
use crate::repositories::UserRepository;
use crate::services::TokenService;

pub struct UserService;

impl UserService {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<User>> {
        UserRepository::paginate(per_page).await
    }

    pub async fn find(id: Uuid) -> laravel::Result<User> {
        UserRepository::find_with_access(id).await
    }

    pub async fn create(full_name: &str, email: &str, password: &Password, role_ids: &Vec<Uuid>) -> laravel::Result<User> {
        // Atomicity: the user row and its role links commit together or not at all.
        let id = db::transaction(async |_| {
            let user = UserRepository::create(full_name, email, password).await?;
            UserRepository::attach_roles(&user, role_ids).await?;
            Ok(user.id)
        })
        .await?;

        Self::find(id).await
    }

    pub async fn update(
        actor_id: Uuid,
        user: &User,
        full_name: &str,
        email: &str,
        enabled: bool,
        account_non_locked: bool,
    ) -> laravel::Result<User> {
        let disabling = !enabled || !account_non_locked;
        if actor_id == user.id && disabling {
            return Err(ApiError::CannotDisableSelf.into());
        }

        db::transaction(async |_| {
            UserRepository::update_profile(user.id, full_name, email, enabled, !account_non_locked).await?;

            // A disabled or locked account must not keep any live session.
            if disabling {
                TokenService::revoke_all(user.id).await?;
            }
            Ok(())
        })
        .await?;

        Self::find(user.id).await
    }

    pub async fn assign_roles(user: &User, role_ids: &Vec<Uuid>) -> laravel::Result<User> {
        UserRepository::sync_roles(user, role_ids).await?;
        Self::find(user.id).await
    }

    pub async fn delete(actor_id: Uuid, user: User) -> laravel::Result<()> {
        if actor_id == user.id {
            return Err(ApiError::CannotDeleteSelf.into());
        }

        UserRepository::delete(user).await
    }
}
