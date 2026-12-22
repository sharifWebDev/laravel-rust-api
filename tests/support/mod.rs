#![allow(dead_code)]

use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub const ADMIN_EMAIL: &str = "admin@example.com";
pub const ADMIN_PASSWORD: &str = "Admin@12345";
pub const USER_PASSWORD: &str = "Passw0rd123";

/// Sends one request and returns `(status, json body)`.
macro_rules! call {
    ($builder:expr, $token:expr, $body:expr) => {{
        let mut request = $builder;
        if let Some(token) = $token {
            request = request.token(token);
        }
        if let Some(body) = $body {
            request = request.json(body);
        }
        let response = request.await;
        let status = response.status().as_u16();
        let body: Value = serde_json::from_str(&response.text()).unwrap_or(Value::Null);
        (status, body)
    }};
}

pub async fn get(app: &Application, uri: &str, token: Option<&str>) -> (u16, Value) {
    call!(app.get(uri), token, None::<Value>)
}

pub async fn post(app: &Application, uri: &str, token: Option<&str>, body: Value) -> (u16, Value) {
    call!(app.post(uri), token, Some(body))
}

pub async fn put(app: &Application, uri: &str, token: Option<&str>, body: Value) -> (u16, Value) {
    call!(app.put(uri), token, Some(body))
}

pub async fn patch(app: &Application, uri: &str, token: Option<&str>, body: Value) -> (u16, Value) {
    call!(app.patch(uri), token, Some(body))
}

pub async fn delete(app: &Application, uri: &str, token: Option<&str>) -> (u16, Value) {
    call!(app.delete(uri), token, None::<Value>)
}

pub async fn login(app: &Application, email: &str, password: &str) -> (u16, Value) {
    post(app, "/api/v1/auth/login", None, json!({ "email": email, "password": password })).await
}

/// `data.result` of an API envelope.
pub fn result(body: &Value) -> &Value {
    &body["data"]["result"]
}

pub async fn admin_token(app: &Application) -> String {
    let (status, body) = login(app, ADMIN_EMAIL, ADMIN_PASSWORD).await;
    assert_eq!(status, 200, "{body}");
    result(&body)["access_token"].as_str().unwrap().to_owned()
}

/// Registers a user and returns the whole auth payload.
pub async fn register(app: &Application, email: &str) -> Value {
    let (status, body) = post(
        app,
        "/api/v1/auth/register",
        None,
        json!({ "full_name": "Test User", "email": email, "password": USER_PASSWORD }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    result(&body).clone()
}

pub async fn role_id(app: &Application, admin: &str, name: &str) -> String {
    let (_, body) = get(app, "/api/v1/roles?size=100", Some(admin)).await;
    result(&body)
        .as_array()
        .expect("roles list")
        .iter()
        .find(|role| role["name"] == name)
        .expect("role exists")["id"]
        .as_str()
        .unwrap()
        .to_owned()
}
