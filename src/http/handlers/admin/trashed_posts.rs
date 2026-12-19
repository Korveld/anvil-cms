use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::posts;
use crate::models::{Post, PostPolicy, User};

/// Deletes a post for good; only posts already in the trash qualify...
pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    if !post.is_trashed() {
        return Ok(redirect!(posts::edit, &post).with("error", "Move the post to the trash first."));
    }

    post.delete().await?;

    Ok(Redirect::to("/admin/posts?trashed=true").with("status", "Post deleted for good."))
}
