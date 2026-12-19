use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::admin::pages;
use crate::models::{Page, PagePolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, page: Page) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::delete, &page).await?;

    if actions::pages::parent_is_trashed(&page).await? {
        return Ok(redirect!(pages::edit, &page).with("error", "Restore the parent page first."));
    }

    let page = actions::pages::restore(page).await?;

    Ok(redirect!(pages::edit, &page).with("status", "Page restored as a draft."))
}
