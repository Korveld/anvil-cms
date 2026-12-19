use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::civil::DateTime;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::admin::posts;
use crate::models::{Post, PostPolicy, SiteSettings, Status, User};

#[laravel::input]
#[validate(authorize(PostPolicy::publish, route))]
pub struct PublishPost {
    /// From `<input type="datetime-local">`, in the site's time zone; empty means now...
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    publish_at: Option<String>,
}

pub async fn store(post: Post, Valid(form): Valid<PublishPost>) -> laravel::Result<Redirect> {
    if post.is_trashed() {
        return Ok(redirect!(posts::edit, &post).with("error", "Restore the post before publishing it."));
    }

    let timezone = SiteSettings::load().await?.timezone;
    let at = match form.publish_at.as_deref() {
        Some(value) => match DateTime::strptime("%Y-%m-%dT%H:%M", value).and_then(|at| at.in_tz(&timezone)) {
            Ok(at) => Some(at.timestamp()),
            Err(_) => invalid!(publish_at => "Enter a valid date and time."),
        },
        None => None,
    };

    let post = actions::posts::publish(post, at).await?;

    let status = if post.status == Status::Scheduled {
        "Post scheduled."
    } else {
        "Post published."
    };

    Ok(redirect!(posts::edit, &post).with("status", status))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, &post).await?;

    let post = actions::posts::unpublish(post).await?;

    Ok(redirect!(posts::edit, &post).with("status", "Post moved back to drafts."))
}
