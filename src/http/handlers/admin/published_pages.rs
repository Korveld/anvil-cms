use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::civil::DateTime;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::admin::pages;
use crate::models::{Page, PagePolicy, SiteSettings, Status, User};

#[laravel::input]
#[validate(authorize(PagePolicy::publish, route))]
pub struct PublishPage {
    /// From `<input type="datetime-local">`, in the site's time zone; empty means now...
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    publish_at: Option<String>,
}

pub async fn store(page: Page, Valid(form): Valid<PublishPage>) -> laravel::Result<Redirect> {
    if page.is_trashed() {
        return Ok(redirect!(pages::edit, &page).with("error", "Restore the page before publishing it."));
    }

    let timezone = SiteSettings::load().await?.timezone;
    let at = match form.publish_at.as_deref() {
        Some(value) => match DateTime::strptime("%Y-%m-%dT%H:%M", value).and_then(|at| at.in_tz(&timezone)) {
            Ok(at) => Some(at.timestamp()),
            Err(_) => invalid!(publish_at => "Enter a valid date and time."),
        },
        None => None,
    };

    let page = actions::pages::publish(page, at).await?;

    let status = if page.status == Status::Scheduled {
        "Page scheduled."
    } else {
        "Page published."
    };

    Ok(redirect!(pages::edit, &page).with("status", status))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, page: Page) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::publish, &page).await?;

    let page = actions::pages::unpublish(page).await?;

    Ok(redirect!(pages::edit, &page).with("status", "Page moved back to drafts."))
}
