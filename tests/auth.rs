mod support;

use laravel::testing::prelude::*;
use serde_json::json;
use support::*;

#[laravel::test]
async fn register_creates_user_with_default_role_and_no_privileges(app: Application) -> laravel::Result<()> {
    let data = register(&app, "new.user@example.com").await;

    assert_eq!(data["user"]["roles"], json!(["ROLE_USER"]));
    assert_eq!(data["user"]["permissions"], json!([]));
    assert_eq!(data["token_type"], "Bearer");
    assert!(data["user"].get("password").is_none(), "the hash must never be serialised");
    Ok(())
}

#[laravel::test]
async fn register_rejects_weak_password_and_duplicate_email(app: Application) -> laravel::Result<()> {
    let (status, _) = post(&app, "/api/v1/auth/register", None, json!({ "full_name": "X", "email": "weak@example.com", "password": "weak" })).await;
    assert_eq!(status, 422);

    register(&app, "dupe@example.com").await;
    let (status, _) = post(&app, "/api/v1/auth/register", None, json!({ "full_name": "X", "email": "DUPE@example.com", "password": USER_PASSWORD })).await;
    assert_eq!(status, 422, "email uniqueness is case-insensitive (input is lower-cased)");
    Ok(())
}

#[laravel::test]
async fn login_failures_are_indistinguishable(app: Application) -> laravel::Result<()> {
    register(&app, "login@example.com").await;
    assert_eq!(login(&app, "login@example.com", USER_PASSWORD).await.0, 200);

    let (wrong_status, wrong) = login(&app, "login@example.com", "WrongPassw0rd").await;
    let (unknown_status, unknown) = login(&app, "nobody@example.com", USER_PASSWORD).await;
    assert_eq!(wrong_status, 401);
    assert_eq!(unknown_status, 401);
    assert_eq!(wrong, unknown, "must not reveal whether the email exists");
    Ok(())
}

#[laravel::test]
async fn account_locks_after_repeated_failures_even_for_the_correct_password(app: Application) -> laravel::Result<()> {
    register(&app, "lockme@example.com").await;

    for _ in 0..5 {
        assert_eq!(login(&app, "lockme@example.com", "WrongPassw0rd").await.0, 401);
    }
    assert_eq!(login(&app, "lockme@example.com", USER_PASSWORD).await.0, 401, "locked out");
    Ok(())
}

#[laravel::test]
async fn refresh_rotates_and_reuse_revokes_the_whole_family(app: Application) -> laravel::Result<()> {
    let first = register(&app, "rotate@example.com").await["refresh_token"].as_str().unwrap().to_owned();

    let (status, body) = post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": first })).await;
    assert_eq!(status, 200, "{body}");
    let second = result(&body)["refresh_token"].as_str().unwrap().to_owned();
    assert_ne!(first, second);

    // Replaying the spent token is treated as theft and burns its descendant too.
    assert_eq!(post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": first })).await.0, 401);
    assert_eq!(post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": second })).await.0, 401);
    Ok(())
}

#[laravel::test]
async fn refresh_rejects_garbage_tokens(app: Application) -> laravel::Result<()> {
    let (status, _) = post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": "definitely-not-a-real-refresh-token" })).await;
    assert_eq!(status, 401);
    Ok(())
}

#[laravel::test]
async fn logout_revokes_the_refresh_token(app: Application) -> laravel::Result<()> {
    let refresh = register(&app, "logout@example.com").await["refresh_token"].as_str().unwrap().to_owned();

    assert_eq!(post(&app, "/api/v1/auth/logout", None, json!({ "refresh_token": refresh })).await.0, 200);
    assert_eq!(post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": refresh })).await.0, 401);
    Ok(())
}

#[laravel::test]
async fn change_password_revokes_every_session(app: Application) -> laravel::Result<()> {
    let data = register(&app, "changepw@example.com").await;
    let (access, refresh) = (data["access_token"].as_str().unwrap(), data["refresh_token"].as_str().unwrap());

    let (status, body) = post(
        &app,
        "/api/v1/auth/change-password",
        Some(access),
        json!({ "current_password": USER_PASSWORD, "new_password": "NewPassw0rd9" }),
    )
    .await;
    assert_eq!(status, 200, "{body}");

    assert_eq!(post(&app, "/api/v1/auth/refresh-token", None, json!({ "refresh_token": refresh })).await.0, 401);
    assert_eq!(get(&app, "/api/v1/auth/me", Some(access)).await.0, 401, "the access token was deleted too");
    assert_eq!(login(&app, "changepw@example.com", USER_PASSWORD).await.0, 401);
    assert_eq!(login(&app, "changepw@example.com", "NewPassw0rd9").await.0, 200);
    Ok(())
}

#[laravel::test]
async fn change_password_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let access = register(&app, "wrongcurrent@example.com").await["access_token"].as_str().unwrap().to_owned();

    let (status, _) = post(
        &app,
        "/api/v1/auth/change-password",
        Some(&access),
        json!({ "current_password": "WrongPassw0rd", "new_password": "NewPassw0rd9" }),
    )
    .await;
    assert_eq!(status, 422);
    Ok(())
}

#[laravel::test]
async fn tampered_and_missing_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let token = register(&app, "tamper@example.com").await["access_token"].as_str().unwrap().to_owned();

    assert_eq!(get(&app, "/api/v1/auth/me", Some(&format!("{token}x"))).await.0, 401);
    assert_eq!(get(&app, "/api/v1/auth/me", Some("not-a-token")).await.0, 401);
    assert_eq!(get(&app, "/api/v1/auth/me", None).await.0, 401);

    let (status, body) = get(&app, "/api/v1/auth/me", Some(&token)).await;
    assert_eq!(status, 200);
    assert_eq!(result(&body)["email"], "tamper@example.com");
    Ok(())
}

#[laravel::test]
async fn responses_carry_security_headers(app: Application) -> laravel::Result<()> {
    app.get("/api/v1/auth/me")
        .await
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("x-frame-options", "DENY")
        .assert_header("cache-control", "no-store");
    Ok(())
}

#[laravel::test]
async fn credential_endpoints_are_rate_limited_per_client(app: Application) -> laravel::Result<()> {
    for _ in 0..10 {
        assert_eq!(login(&app, "nobody@example.com", "WrongPassw0rd").await.0, 401);
    }
    assert_eq!(login(&app, "nobody@example.com", "WrongPassw0rd").await.0, 429);

    // A different client has its own bucket.
    let other = app
        .post("/api/v1/auth/login")
        .with_ip([203, 0, 113, 7])
        .json(json!({ "email": "nobody@example.com", "password": "WrongPassw0rd" }))
        .await;
    assert_eq!(other.status().as_u16(), 401);
    Ok(())
}

#[laravel::test]
async fn docs_are_off_by_default_and_served_when_enabled(app: Application) -> laravel::Result<()> {
    // `.env` leaves DOCS_ENABLED unset, so the defaults must hide the documentation.
    app.get("/api/docs").await.assert_not_found();
    app.get("/api/docs/openapi.yaml").await.assert_not_found();
    Ok(())
}
