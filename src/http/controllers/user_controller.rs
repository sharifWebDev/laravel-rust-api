use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::enums::Message;
use crate::http::api_response::ApiResponse;
use crate::http::inputs::{AssignRoles, PageSize, StoreUser, UpdateUser};
use crate::http::resources::UserResource;
use crate::models::User;
use crate::policies::UserPolicy;
use crate::services::UserService;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<ApiResponse<Vec<UserResource>>> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = UserService::paginate(page.per_page()).await?;

    Ok(ApiResponse::paginated(Message::UsersFetched, users.map(UserResource::from)))
}

pub async fn show(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<ApiResponse<UserResource>> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let user = UserService::find(user.id).await?;

    Ok(ApiResponse::ok(Message::UserFetched, user.into()))
}

pub async fn store(Valid(input): Valid<StoreUser>) -> laravel::Result<ApiResponse<UserResource>> {
    let user = UserService::create(&input.full_name, &input.email, &input.password, &input.role_ids).await?;

    Ok(ApiResponse::created(Message::UserCreated, user.into()))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<ApiResponse<UserResource>> {
    let user = UserService::update(
        actor.id,
        &user,
        &input.full_name,
        &input.email,
        input.enabled,
        input.account_non_locked,
    )
    .await?;

    Ok(ApiResponse::ok(Message::UserUpdated, user.into()))
}

pub async fn assign_roles(user: User, Valid(input): Valid<AssignRoles>) -> laravel::Result<ApiResponse<UserResource>> {
    let user = UserService::assign_roles(&user, &input.role_ids).await?;

    Ok(ApiResponse::ok(Message::UserRolesAssigned, user.into()))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<ApiResponse<()>> {
    actor.authorize(UserPolicy::delete, ()).await?;

    UserService::delete(actor.id, user).await?;

    Ok(ApiResponse::message(Message::UserDeleted))
}
