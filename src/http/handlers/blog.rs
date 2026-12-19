use laravel::prelude::*;
use laravel::view::View;

use crate::models::Post;

pub async fn show(Params(slug): Params<String>) -> laravel::Result<View> {
    let post = Post::query()
        .filter(Post::slug.eq(slug) & Post::published())
        .with((Post::author, Post::categories, Post::tags))
        .first_or_fail()
        .await?;

    let paragraphs = paragraphs(&post.content);
    let description = post.summary();

    Ok(view("blog.show", data! { post, paragraphs, description }))
}

/// Until Markdown rendering arrives, content is shown as escaped plain-text paragraphs...
fn paragraphs(content: &str) -> Vec<String> {
    content
        .split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .map(str::to_owned)
        .collect()
}
