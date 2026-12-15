//! Interactive API documentation. The OpenAPI document is maintained by hand in
//! `docs/openapi.yaml` (the framework has no OpenAPI generator) and embedded in the binary.
//! Disabled unless `DOCS_ENABLED=true`, so production exposes nothing by default.

use laravel::prelude::*;
use laravel::view::Html;

use crate::config::security::Security;

const SPEC: &str = include_str!("../../../docs/openapi.yaml");

const UI: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Role-Based Auth API</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script src="/api/docs/init.js"></script>
</body>
</html>"#;

const INIT: &str = r#"window.ui = SwaggerUIBundle({
  url: '/api/docs/openapi.yaml',
  dom_id: '#swagger-ui',
  persistAuthorization: false,
  tryItOutEnabled: true
});"#;

fn ensure_enabled() -> laravel::Result<()> {
    if laravel::config().section::<Security>().docs_enabled {
        Ok(())
    } else {
        laravel::abort!(404)
    }
}

pub async fn ui() -> laravel::Result<Html> {
    ensure_enabled()?;
    Ok(Html::raw(UI))
}

pub async fn init_script() -> laravel::Result<Response> {
    ensure_enabled()?;
    Ok(Html::raw(INIT).with_header("content-type", "text/javascript; charset=utf-8"))
}

pub async fn spec() -> laravel::Result<Response> {
    ensure_enabled()?;
    Ok(Html::raw(SPEC).with_header("content-type", "application/yaml; charset=utf-8"))
}
