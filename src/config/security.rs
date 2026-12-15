use laravel::config::Section;

/// Authentication hardening knobs, all overridable from the environment.
#[derive(Debug, Clone, Section)]
pub struct Security {
    #[env("ACCESS_TOKEN_TTL_MINUTES", default = 15)]
    pub access_token_ttl_minutes: i64,

    #[env("REFRESH_TOKEN_TTL_DAYS", default = 7)]
    pub refresh_token_ttl_days: i64,

    /// Failed logins before the account is locked out.
    #[env("MAX_FAILED_LOGINS", default = 5)]
    pub max_failed_logins: i32,

    #[env("LOCKOUT_MINUTES", default = 15)]
    pub lockout_minutes: i64,

    /// Serve Swagger UI at /api/docs. Off by default: enable it in development only.
    #[env("DOCS_ENABLED", default = false)]
    pub docs_enabled: bool,

    #[env("SEED_ADMIN_EMAIL", default = "admin@example.com")]
    pub seed_admin_email: String,

    /// Used only by the RBAC seeder. The default is refused in production.
    #[env("SEED_ADMIN_PASSWORD", default = "Admin@12345")]
    pub seed_admin_password: String,
}
