use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::admin::posts;
use crate::models::{Post, PostPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    let post = actions::posts::restore(post).await?;

    Ok(redirect!(posts::edit, &post).with("status", "Post restored as a draft."))
}
