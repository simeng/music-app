use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("releases", |table| {
            table.id();
            table.text("artist");
            table.text("title");
            table.string("medium").length(50).nullable();
            table.text("genre").nullable();
            table.text("style").nullable();
            table.text("label").nullable();
            table.string("released").length(16).nullable();
            table.small_integer("year").nullable();
            table.timestamps();

            table.full_text(["artist", "title"]);
        })
        .await?;

    tx.schema()
        .create("release_barcodes", |table| {
            table.id();
            table.foreign_id("release_id").constrained().cascade_on_delete();
            table.string("barcode").length(32);

            table.unique(["barcode", "release_id"]);
        })
        .await
}
