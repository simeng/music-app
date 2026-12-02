use laravel::prelude::*;

use crate::http::handlers::products;

pub fn routes(route: &mut Router) {
    route.get("/", products::index);
    route.get("/product/{barcode}", products::show);

    route.fallback(async || laravel::abort(404));
}
