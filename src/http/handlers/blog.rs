use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::models::Post;
use crate::support::markdown;

pub async fn show(Params(slug): Params<String>) -> laravel::Result<View> {
    let post = Post::query()
        .filter(Post::slug.eq(slug) & Post::published())
        .with((Post::author, Post::categories, Post::tags))
        .first_or_fail()
        .await?;

    let body = Html::raw(markdown::render(&post.content));
    let description = post.summary();

    Ok(view("blog.show", data! { post, description }).with_html("body", body))
}
