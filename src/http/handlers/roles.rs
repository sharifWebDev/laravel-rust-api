use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::http::errors::ApiError;
use crate::http::inputs::{AssignPermissions, CreateRole, PageSize, UpdateRole};
use crate::http::responses::{MessageResponse, RoleResponse};
use crate::models::{Role, User};
use crate::policies::RolePolicy;

async fn load_role(id: Uuid) -> laravel::Result<Role> {
    Role::query().with(Role::permissions).find_or_fail(id).await
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<Json<Paginator<RoleResponse>>> {
    actor.authorize(RolePolicy::view_any, ()).await?;

    let roles = Role::query()
        .with(Role::permissions)
        .order_by(Role::created_at.asc())
        .order_by(Role::id.asc())
        .paginate(page.per_page())
        .await?
        .map(RoleResponse::from_model);

    Ok(Json(roles))
}

pub async fn show(Authenticated(actor): Authenticated<User>, role: Role) -> laravel::Result<Json<RoleResponse>> {
    actor.authorize(RolePolicy::view_any, ()).await?;
    Ok(Json(RoleResponse::from_model(load_role(role.id).await?)))
}

pub async fn store(Valid(input): Valid<CreateRole>) -> laravel::Result<(StatusCode, Json<RoleResponse>)> {
    let description = input.description.unwrap_or_default();
    let role = create!(Role { name: &input.name, description: &description }).await?;

    Ok((StatusCode::CREATED, Json(RoleResponse::from_model(load_role(role.id).await?))))
}

pub async fn update(role: Role, Valid(input): Valid<UpdateRole>) -> laravel::Result<Json<RoleResponse>> {
    if role.is_system() && role.name != input.name {
        return Err(ApiError::ProtectedResource.into());
    }

    let description = input.description.unwrap_or_default();
    update!(Role::query().filter(Role::id.eq(role.id)) { name: &input.name, description: &description }).await?;

    Ok(Json(RoleResponse::from_model(load_role(role.id).await?)))
}

/// Replaces the role's permission set in one transaction-safe `sync`.
pub async fn assign_permissions(role: Role, Valid(input): Valid<AssignPermissions>) -> laravel::Result<Json<RoleResponse>> {
    role.permissions().sync(&input.permission_ids).await?;
    Ok(Json(RoleResponse::from_model(load_role(role.id).await?)))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, role: Role) -> laravel::Result<Json<MessageResponse>> {
    actor.authorize(RolePolicy::delete, ()).await?;
    if role.is_system() {
        return Err(ApiError::ProtectedResource.into());
    }

    role.delete().await?;
    Ok(Json(MessageResponse { message: "Role deleted successfully" }))
}
