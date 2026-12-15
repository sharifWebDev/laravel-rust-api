use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{Relation, create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::errors::ApiError;
use crate::http::handlers::auth::load_user;
use crate::http::inputs::{AssignRoles, PageSize, StoreUser, UpdateUser};
use crate::http::responses::{MessageResponse, UserResponse};
use crate::models::{Role, User};
use crate::policies::UserPolicy;
use crate::services::tokens;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<Json<Paginator<UserResponse>>> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .with(User::roles.with(Role::permissions))
        .order_by(User::created_at.asc())
        .order_by(User::id.asc())
        .paginate(page.per_page())
        .await?
        .map(UserResponse::from_model);

    Ok(Json(users))
}

pub async fn show(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Json<UserResponse>> {
    actor.authorize(UserPolicy::view_any, ()).await?;
    Ok(Json(UserResponse::from_model(load_user(user.id).await?)))
}

pub async fn store(Valid(input): Valid<StoreUser>) -> laravel::Result<(StatusCode, Json<UserResponse>)> {
    // Atomicity: the user row and its role links commit together or not at all.
    let id = db::transaction(async |_| {
        let user = create!(User {
            full_name: &input.full_name,
            email: &input.email,
            password: &input.password,
        })
        .await?;
        user.roles().attach(&input.role_ids).await?;
        Ok(user.id)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(UserResponse::from_model(load_user(id).await?))))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Json<UserResponse>> {
    let disabling = !input.enabled || !input.account_non_locked;
    if actor.id == user.id && disabling {
        return Err(ApiError::CannotDisableSelf.into());
    }

    db::transaction(async |_| {
        update!(User::query().filter(User::id.eq(user.id)) {
            full_name: &input.full_name,
            email: &input.email,
            is_active: input.enabled,
            is_locked: !input.account_non_locked,
        })
        .await?;

        // A disabled or locked account must not keep any live session.
        if disabling {
            tokens::revoke_all(user.id).await?;
        }
        Ok(())
    })
    .await?;

    Ok(Json(UserResponse::from_model(load_user(user.id).await?)))
}

pub async fn assign_roles(user: User, Valid(input): Valid<AssignRoles>) -> laravel::Result<Json<UserResponse>> {
    user.roles().sync(&input.role_ids).await?;
    Ok(Json(UserResponse::from_model(load_user(user.id).await?)))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Json<MessageResponse>> {
    actor.authorize(UserPolicy::delete, ()).await?;
    if actor.id == user.id {
        return Err(ApiError::CannotDeleteSelf.into());
    }

    user.delete().await?;
    Ok(Json(MessageResponse { message: "User deleted successfully" }))
}
