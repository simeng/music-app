use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Release {
    pub id: i64,
    pub artist: String,
    pub title: String,
    pub medium: Option<String>,
    pub genre: Option<String>,
    pub style: Option<String>,
    pub label: Option<String>,
    pub released: Option<String>,
    pub year: Option<i16>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ReleaseBarcode {
    pub id: i64,
    pub release_id: i64,
    pub barcode: String,
}

#[factory(Release)]
pub struct ReleaseFactory;

impl ReleaseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Release> {
        create!(Release {
            artist: fake.name(),
            title: fake.sentence(),
            medium: Some("Vinyl"),
            genre: Some("Electronic"),
            style: Some("House"),
            label: Some("Test Label"),
            released: Some("1999-03-00"),
            year: Some(1999),
        })
    }
}
