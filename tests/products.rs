use app::models::{Release, ReleaseBarcode};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_search_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_search_page_lists_releases_matching_a_barcode(app: Application) -> laravel::Result<()> {
    let release = Release::factory().create().await?;
    create!(ReleaseBarcode {
        release_id: release.id,
        barcode: "074646362822"
    })
    .await?;
    let unrelated = Release::factory().create().await?;
    create!(ReleaseBarcode {
        release_id: unrelated.id,
        barcode: "093624755524"
    })
    .await?;

    app.get("/?q=074646362822")
        .await
        .assert_inertia()
        .component("Search")
        .has_count("releases", 1)
        .satisfies("releases", |releases: Vec<serde_json::Value>| {
            releases[0].get("id") == Some(&serde_json::json!(release.id))
        });

    Ok(())
}

#[laravel::test]
async fn the_search_page_lists_releases_matching_an_artist_or_title(app: Application) -> laravel::Result<()> {
    let release = Release::factory()
        .state(|release, _| release.artist("Quixotic Fjord").title("Neon Harbour"))
        .create()
        .await?;

    app.get("/?q=quixotic%20fjord")
        .await
        .assert_inertia()
        .component("Search")
        .satisfies("releases", |releases: Vec<serde_json::Value>| {
            releases
                .iter()
                .any(|r| r.get("id") == Some(&serde_json::json!(release.id)))
        });

    Ok(())
}

#[laravel::test]
async fn the_product_page_shows_all_releases_sharing_a_barcode(app: Application) -> laravel::Result<()> {
    let (first, second) = (Release::factory().create().await?, Release::factory().create().await?);
    create!(ReleaseBarcode {
        release_id: first.id,
        barcode: "074646362822"
    })
    .await?;
    create!(ReleaseBarcode {
        release_id: second.id,
        barcode: "074646362822"
    })
    .await?;

    app.get("/product/074646362822")
        .await
        .assert_inertia()
        .component("Product")
        .has_count("releases", 2)
        .satisfies("releases", |releases: Vec<serde_json::Value>| {
            releases
                .iter()
                .any(|r| r.get("id") == Some(&serde_json::json!(first.id)))
                && releases
                    .iter()
                    .any(|r| r.get("id") == Some(&serde_json::json!(second.id)))
        });

    Ok(())
}

#[laravel::test]
async fn the_product_page_is_missing_for_an_unknown_barcode(app: Application) {
    app.get("/product/074646362822").await.assert_status(404);
}
