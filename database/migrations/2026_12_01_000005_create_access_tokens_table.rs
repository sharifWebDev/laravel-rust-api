use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("access_tokens", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            // Only the SHA-256 of the token is stored: a database leak yields no usable credentials.
            table.char("token_hash").length(64).unique();
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
