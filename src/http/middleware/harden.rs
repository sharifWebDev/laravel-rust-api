use laravel::http::{Next, Request, Response, middleware};

/// Hardening headers for an API that never serves HTML - except the opt-in Swagger UI page,
/// which gets a CSP that only additionally allows the Swagger UI assets from jsDelivr.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let is_docs = request.path().starts_with("/api/docs");

    let csp = if is_docs {
        "default-src 'none'; script-src 'self' https://cdn.jsdelivr.net; style-src 'self' https://cdn.jsdelivr.net 'unsafe-inline'; \
         img-src 'self' data: https://cdn.jsdelivr.net; connect-src 'self'; frame-ancestors 'none'"
    } else {
        "default-src 'none'; frame-ancestors 'none'"
    };

    next.run(request)
        .await
        .with_header("x-content-type-options", "nosniff")
        .with_header("x-frame-options", "DENY")
        .with_header("referrer-policy", "no-referrer")
        .with_header("cache-control", "no-store")
        .with_header("content-security-policy", csp)
        .with_header("permissions-policy", "geolocation=(), microphone=(), camera=()")
}
