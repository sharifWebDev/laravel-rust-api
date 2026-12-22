use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::enums::Message;
use crate::http::api_response::ApiResponse;
use crate::http::inputs::{AssignPermissions, CreateRole, PageSize, UpdateRole};
use crate::http::resources::RoleResource;
use crate::models::{Role, User};
use crate::policies::RolePolicy;
use crate::services::RoleService;

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(page): Query<PageSize>,
) -> laravel::Result<ApiResponse<Vec<RoleResource>>> {
    actor.authorize(RolePolicy::view_any, ()).await?;

    let roles = RoleService::paginate(page.per_page()).await?;

    Ok(ApiResponse::paginated(Message::RolesFetched, roles.map(RoleResource::from)))
}

pub async fn show(Authenticated(actor): Authenticated<User>, role: Role) -> laravel::Result<ApiResponse<RoleResource>> {
    actor.authorize(RolePolicy::view_any, ()).await?;

    let role = RoleService::find(role.id).await?;

    Ok(ApiResponse::ok(Message::RoleFetched, role.into()))
}

pub async fn store(Valid(input): Valid<CreateRole>) -> laravel::Result<ApiResponse<RoleResource>> {
    let description = input.description.unwrap_or_default();
    let role = RoleService::create(&input.name, &description).await?;

    Ok(ApiResponse::created(Message::RoleCreated, role.into()))
}

pub async fn update(role: Role, Valid(input): Valid<UpdateRole>) -> laravel::Result<ApiResponse<RoleResource>> {
    let description = input.description.unwrap_or_default();
    let role = RoleService::update(&role, &input.name, &description).await?;

    Ok(ApiResponse::ok(Message::RoleUpdated, role.into()))
}

pub async fn assign_permissions(role: Role, Valid(input): Valid<AssignPermissions>) -> laravel::Result<ApiResponse<RoleResource>> {
    let role = RoleService::assign_permissions(&role, &input.permission_ids).await?;

    Ok(ApiResponse::ok(Message::RolePermissionsAssigned, role.into()))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, role: Role) -> laravel::Result<ApiResponse<()>> {
    actor.authorize(RolePolicy::delete, ()).await?;

    RoleService::delete(role).await?;

    Ok(ApiResponse::message(Message::RoleDeleted))
}
