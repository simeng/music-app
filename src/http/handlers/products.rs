use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Release, ReleaseBarcode};

#[laravel::query]
pub struct SearchFilters {
    pub q: Option<String>,
}

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let q = filters.q.filter(|q| !q.is_empty());

    let Some(q) = q else {
        return Ok(inertia::render(
            "Search",
            props! {
                q => None::<String>,
                releases => Vec::<Release>::new(),
                barcodes => HashMap::<i64, Vec<String>>::new(),
            },
        ));
    };

    let releases = if is_barcode(&q) {
        let releases_by_barcode = Release::query().filter(
            Release::id.is_in(
                ReleaseBarcode::query()
                    .filter(ReleaseBarcode::barcode.eq(&q))
                    .select_column(ReleaseBarcode::release_id),
            ),
        );
        releases_by_barcode.order_by(Release::id).limit(100).get().await?
    } else {
        let search = db::search(["artist", "title"], &q).websearch();
        Release::query()
            .filter(search.clone())
            .order_by(search)
            .limit(100)
            .get()
            .await?
    };

    let barcodes = barcodes_for(&releases).await?;

    Ok(inertia::render("Search", props! { q => Some(q), releases, barcodes }))
}

pub async fn show(Params(barcode): Params<String>) -> laravel::Result<Page> {
    let releases = Release::query()
        .filter(
            Release::id.is_in(
                ReleaseBarcode::query()
                    .filter(ReleaseBarcode::barcode.eq(&barcode))
                    .select_column(ReleaseBarcode::release_id),
            ),
        )
        .order_by(Release::id)
        .limit(100)
        .get()
        .await?;

    laravel::abort_unless(!releases.is_empty(), 404)?;

    let barcodes = barcodes_for(&releases).await?;

    Ok(inertia::render("Product", props! { barcode, releases, barcodes }))
}

async fn barcodes_for(releases: &[Release]) -> laravel::Result<HashMap<i64, Vec<String>>> {
    if releases.is_empty() {
        return Ok(HashMap::new());
    }

    let ids = releases.iter().map(|release| release.id);
    let rows = ReleaseBarcode::query()
        .filter(ReleaseBarcode::release_id.is_in(ids))
        .order_by(ReleaseBarcode::id)
        .get()
        .await?;

    Ok(rows.into_iter().fold(HashMap::new(), |mut map, row| {
        map.entry(row.release_id).or_default().push(row.barcode);
        map
    }))
}

fn is_barcode(query: &str) -> bool {
    (5..=20).contains(&query.len()) && query.bytes().all(|b| b.is_ascii_digit())
}
