use laravel::console::{Console, command};

use crate::services::TokenService;

/// Delete access and refresh tokens that expired more than a day ago.
#[command("tokens:purge")]
async fn purge(console: &mut Console) -> laravel::Result<()> {
    let removed = TokenService::purge_expired().await?;
    console.line(format!("Removed {removed} expired tokens."));
    Ok(())
}
