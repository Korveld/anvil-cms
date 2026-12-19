use laravel::prelude::*;

use crate::http::handlers::{admin, home, posts};
use crate::http::middleware::share_admin_context;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/blog/{slug}", posts::show);

    route.prefix("/admin").middleware(share_admin_context).group(|route| {
        route.get("/", admin::dashboard::show);
        route.get("/styleguide", admin::styleguide::show);
    });

    route.fallback(async || laravel::abort(404));
}
