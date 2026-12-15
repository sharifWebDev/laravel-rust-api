use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::errors::ApiError;
use crate::http::inputs::{CreatePermission, PageSize, UpdatePermission};
use crate::http::responses::{MessageResponse, PermissionResponse};
use crate::models::{Permission, User};
use crate::policies::PermissionPolicy;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<Json<Paginator<PermissionResponse>>> {
    actor.authorize(PermissionPolicy::view_any, ()).await?;

    let permissions = Permission::query()
        .order_by(Permission::name.asc())
        .paginate(page.per_page())
        .await?
        .map(PermissionResponse::from_model);

    Ok(Json(permissions))
}

pub async fn show(Authenticated(actor): Authenticated<User>, permission: Permission) -> laravel::Result<Json<PermissionResponse>> {
    actor.authorize(PermissionPolicy::view_any, ()).await?;
    Ok(Json(PermissionResponse::from_model(permission)))
}

pub async fn store(Valid(input): Valid<CreatePermission>) -> laravel::Result<(StatusCode, Json<PermissionResponse>)> {
    let description = input.description.unwrap_or_default();
    let permission = create!(Permission { name: &input.name, description: &description }).await?;

    Ok((StatusCode::CREATED, Json(PermissionResponse::from_model(permission))))
}

pub async fn update(permission: Permission, Valid(input): Valid<UpdatePermission>) -> laravel::Result<Json<PermissionResponse>> {
    // Renaming a permission the API itself checks would silently disable an endpoint's authorization.
    if permission.is_system() && permission.name != input.name {
        return Err(ApiError::ProtectedResource.into());
    }

    let description = input.description.unwrap_or_default();
    update!(Permission::query().filter(Permission::id.eq(permission.id)) { name: &input.name, description: &description }).await?;

    Ok(Json(PermissionResponse::from_model(Permission::find_or_fail(permission.id).await?)))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, permission: Permission) -> laravel::Result<Json<MessageResponse>> {
    actor.authorize(PermissionPolicy::delete, ()).await?;
    if permission.is_system() {
        return Err(ApiError::ProtectedResource.into());
    }

    permission.delete().await?;
    Ok(Json(MessageResponse { message: "Permission deleted successfully" }))
}
