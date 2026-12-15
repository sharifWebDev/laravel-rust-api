use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.uuid("id").primary();
            table.string("full_name").length(120);
            // Normalised to lower case on the way in; the unique index is the race-proof
            // final guard against duplicate accounts.
            table.string("email").length(190).unique();
            table.string("password");
            table.remember_token();
            table.boolean("is_active").default(true);
            table.boolean("is_locked").default(false);
            table.integer("failed_login_attempts").default(0);
            table.timestamp("locked_until").nullable();
            table.timestamps();
        })
        .await
}
