use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::admin::{categories, pages, posts, tags};
use crate::http::handlers::{admin, blog, home};
use crate::http::middleware::share_admin_context;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/blog/{slug}", blog::show);

    route.prefix("/admin").group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            route.get("/login", admin::sessions::create);
            route.post("/login", admin::sessions::store);
        });

        route.middleware((Authenticate, share_admin_context)).group(|route| {
            route.get("/", admin::dashboard::show);
            route.post("/logout", admin::sessions::destroy);
            route.get("/styleguide", admin::styleguide::show);

            resource!(posts).except([Action::Show]);
            route.post("/posts/{post}/publication", admin::published_posts::store);
            route.delete("/posts/{post}/publication", admin::published_posts::destroy);
            route.post("/posts/{post}/restoration", admin::restored_posts::store);
            route.delete("/trash/{post}", admin::trashed_posts::destroy);
            resource!(pages).except([Action::Show]);
            route.post("/pages/{page}/publication", admin::published_pages::store);
            route.delete("/pages/{page}/publication", admin::published_pages::destroy);
            route.post("/pages/{page}/restoration", admin::restored_pages::store);
            route.delete("/trash/pages/{page}", admin::trashed_pages::destroy);
            route.post("/previews", admin::previews::store);
            resource!(categories).except([Action::Create, Action::Show]);
            resource!(tags).except([Action::Create, Action::Show]);
        });
    });

    route.fallback(async || laravel::abort(404));
}
