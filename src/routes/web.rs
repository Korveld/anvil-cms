use laravel::prelude::*;

use crate::http::handlers::{posts, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/blog/{slug}", posts::show);

    route.fallback(async || laravel::abort(404));
}
