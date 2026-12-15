use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.uuid("id").primary();
            table.string("name").length(100).unique();
            table.string("description").default("");
            table.timestamps();
        })
        .await
}
