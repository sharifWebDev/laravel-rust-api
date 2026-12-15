use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("refresh_tokens", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            // Links a rotation chain: replaying a used token revokes the whole family.
            table.uuid("family_id").index();
            table.char("token_hash").length(64).unique();
            table.timestamp("expires_at").index();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await
}
