use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::enums::Message;
use crate::http::api_response::ApiResponse;
use crate::http::inputs::{CreatePermission, PageSize, UpdatePermission};
use crate::http::resources::PermissionResource;
use crate::models::{Permission, User};
use crate::policies::PermissionPolicy;
use crate::services::PermissionService;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<ApiResponse<Vec<PermissionResource>>> {
    actor.authorize(PermissionPolicy::view_any, ()).await?;

    let permissions = PermissionService::paginate(page.per_page()).await?;

    Ok(ApiResponse::paginated(Message::PermissionsFetched, permissions.map(PermissionResource::from)))
}

pub async fn show(
    Authenticated(actor): Authenticated<User>,
    permission: Permission,
) -> laravel::Result<ApiResponse<PermissionResource>> {
    actor.authorize(PermissionPolicy::view_any, ()).await?;

    Ok(ApiResponse::ok(Message::PermissionFetched, permission.into()))
}

pub async fn store(Valid(input): Valid<CreatePermission>) -> laravel::Result<ApiResponse<PermissionResource>> {
    let description = input.description.unwrap_or_default();
    let permission = PermissionService::create(&input.name, &description).await?;

    Ok(ApiResponse::created(Message::PermissionCreated, permission.into()))
}

pub async fn update(
    permission: Permission,
    Valid(input): Valid<UpdatePermission>,
) -> laravel::Result<ApiResponse<PermissionResource>> {
    let description = input.description.unwrap_or_default();
    let permission = PermissionService::update(&permission, &input.name, &description).await?;

    Ok(ApiResponse::ok(Message::PermissionUpdated, permission.into()))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    permission: Permission,
) -> laravel::Result<ApiResponse<()>> {
    actor.authorize(PermissionPolicy::delete, ()).await?;

    PermissionService::delete(permission).await?;

    Ok(ApiResponse::message(Message::PermissionDeleted))
}
