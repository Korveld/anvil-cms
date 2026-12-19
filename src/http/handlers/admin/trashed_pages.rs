use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::admin::pages;
use crate::models::{Page, PagePolicy, User};

/// Deletes a page for good; only pages already in the trash, with no subpages left, qualify...
pub async fn destroy(Authenticated(user): Authenticated<User>, page: Page) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::delete, &page).await?;

    if !page.is_trashed() {
        return Ok(redirect!(pages::edit, &page).with("error", "Move the page to the trash first."));
    }

    // Its subpages are in the trash too; deleting it first would turn them into root pages whose slugs may clash...
    if actions::pages::has_children(&page).await? {
        return Ok(redirect!(pages::edit, &page).with("error", "Delete this page's subpages first."));
    }

    page.delete().await?;

    Ok(Redirect::to("/admin/pages?trashed=true").with("status", "Page deleted for good."))
}
