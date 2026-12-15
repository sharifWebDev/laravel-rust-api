mod support;

use laravel::testing::prelude::*;
use serde_json::json;
use support::*;

#[laravel::test]
async fn permissions_gate_every_management_endpoint(app: Application) -> laravel::Result<()> {
    let user = register(&app, "plain@example.com").await["access_token"].as_str().unwrap().to_owned();
    let admin = admin_token(&app).await;

    for uri in ["/api/v1/users", "/api/v1/roles", "/api/v1/permissions"] {
        assert_eq!(get(&app, uri, None).await.0, 401, "{uri} unauthenticated");
        assert_eq!(get(&app, uri, Some(&user)).await.0, 403, "{uri} without permission");
        assert_eq!(get(&app, uri, Some(&admin)).await.0, 200, "{uri} as admin");
    }
    Ok(())
}

#[laravel::test]
async fn unprivileged_callers_get_403_before_any_validation(app: Application) -> laravel::Result<()> {
    let user = register(&app, "prober@example.com").await["access_token"].as_str().unwrap().to_owned();

    // An empty body would be a 422 for an authorised caller - the 403 proves authorisation
    // runs first, so a low-privilege account can't probe uniqueness rules.
    let (status, _) = post(&app, "/api/v1/users", Some(&user), json!({})).await;
    assert_eq!(status, 403);
    Ok(())
}

#[laravel::test]
async fn role_changes_take_effect_immediately_without_a_new_token(app: Application) -> laravel::Result<()> {
    let admin = admin_token(&app).await;
    let data = register(&app, "promote@example.com").await;
    let (token, id) = (data["access_token"].as_str().unwrap(), data["user"]["id"].as_str().unwrap());
    assert_eq!(get(&app, "/api/v1/users", Some(token)).await.0, 403);

    let admin_role = role_id(&app, &admin, "ROLE_ADMIN").await;
    let (status, body) = patch(&app, &format!("/api/v1/users/{id}/roles"), Some(&admin), json!({ "role_ids": [admin_role] })).await;
    assert_eq!(status, 200, "{body}");

    assert_eq!(get(&app, "/api/v1/users", Some(token)).await.0, 200, "same token, new privileges");
    Ok(())
}

#[laravel::test]
async fn disabling_a_user_kills_their_access_and_sessions(app: Application) -> laravel::Result<()> {
    let admin = admin_token(&app).await;
    let data = register(&app, "disable@example.com").await;
    let (token, refresh, id) = (
        data["access_token"].as_str().unwrap(),
        data["refresh_token"].as_str().unwrap(),
        data["user"]["id"].as_str().unwrap(),
    );

    let (status, body) = put(
        &app,
        &format!("/api/v1/users/{id}"),
        Some(&admin),
        json!({ "full_name": "Disabled", "email": "disable@example.com", "enabled": false, "account_non_locked": true }),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    assert_eq!(get(&app, "/api/v1/auth/me", Some(token)).await.0, 401);
    assert_eq!(post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": refresh })).await.0, 401);
    assert_eq!(login(&app, "disable@example.com", USER_PASSWORD).await.0, 403);
    Ok(())
}

#[laravel::test]
async fn admin_manages_users_end_to_end(app: Application) -> laravel::Result<()> {
    let admin = admin_token(&app).await;
    let user_role = role_id(&app, &admin, "ROLE_USER").await;

    let (status, created) = post(
        &app,
        "/api/v1/users",
        Some(&admin),
        json!({ "full_name": "Created", "email": "created@example.com", "password": USER_PASSWORD, "role_ids": [user_role] }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let id = created["id"].as_str().unwrap().to_owned();
    assert_eq!(created["roles"], json!(["ROLE_USER"]));
    assert!(created.get("password").is_none());

    let (status, updated) = put(
        &app,
        &format!("/api/v1/users/{id}"),
        Some(&admin),
        json!({ "full_name": "Renamed", "email": "created@example.com", "enabled": true, "account_non_locked": true }),
    )
    .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(updated["full_name"], "Renamed");

    assert_eq!(delete(&app, &format!("/api/v1/users/{id}"), Some(&admin)).await.0, 200);
    assert_eq!(get(&app, &format!("/api/v1/users/{id}"), Some(&admin)).await.0, 404);
    Ok(())
}

#[laravel::test]
async fn admin_cannot_delete_themselves_and_unknown_ids_are_404(app: Application) -> laravel::Result<()> {
    let admin = admin_token(&app).await;
    let (_, me) = get(&app, "/api/v1/auth/me", Some(&admin)).await;
    let my_id = me["id"].as_str().unwrap();

    assert_eq!(delete(&app, &format!("/api/v1/users/{my_id}"), Some(&admin)).await.0, 400);
    assert_eq!(get(&app, "/api/v1/users/6f1b6a4e-5d3c-4e9e-9a41-0f5f2d6a9b11", Some(&admin)).await.0, 404);
    Ok(())
}

#[laravel::test]
async fn roles_and_permissions_crud_with_guardrails(app: Application) -> laravel::Result<()> {
    let admin = admin_token(&app).await;

    let (status, perm) = post(&app, "/api/v1/permissions", Some(&admin), json!({ "name": "reports:read", "description": "Read reports" })).await;
    assert_eq!(status, 201, "{perm}");
    let perm_id = perm["id"].as_str().unwrap().to_owned();
    assert_eq!(post(&app, "/api/v1/permissions", Some(&admin), json!({ "name": "reports:read" })).await.0, 422);
    assert_eq!(post(&app, "/api/v1/permissions", Some(&admin), json!({ "name": "Bad Name" })).await.0, 422);

    let (status, role) = post(&app, "/api/v1/roles", Some(&admin), json!({ "name": "ROLE_MANAGER", "description": "Manager" })).await;
    assert_eq!(status, 201, "{role}");
    let role_id_new = role["id"].as_str().unwrap().to_owned();
    assert_eq!(post(&app, "/api/v1/roles", Some(&admin), json!({ "name": "role_lower" })).await.0, 422);

    let (status, assigned) = patch(&app, &format!("/api/v1/roles/{role_id_new}/permissions"), Some(&admin), json!({ "permission_ids": [perm_id] })).await;
    assert_eq!(status, 200, "{assigned}");
    assert_eq!(assigned["permissions"], json!(["reports:read"]));

    // Built-in roles / permissions are protected.
    let admin_role = role_id(&app, &admin, "ROLE_ADMIN").await;
    assert_eq!(delete(&app, &format!("/api/v1/roles/{admin_role}"), Some(&admin)).await.0, 400);

    // Custom ones can be deleted.
    assert_eq!(delete(&app, &format!("/api/v1/roles/{role_id_new}"), Some(&admin)).await.0, 200);
    assert_eq!(delete(&app, &format!("/api/v1/permissions/{perm_id}"), Some(&admin)).await.0, 200);
    Ok(())
}
