use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_user", |table| {
            table.foreign_uuid("role_id").constrained().cascade_on_delete();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();

            // A user can hold a role only once.
            table.primary(["role_id", "user_id"]);
        })
        .await
}
