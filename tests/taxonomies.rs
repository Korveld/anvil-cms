use app::models::{Category, Post, Tag};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_loads_its_categories_and_tags(_app: Application) -> laravel::Result<()> {
    let news = Category::factory().create().await?;
    let tags = Tag::factory().count(2).create().await?;
    let post = Post::factory()
        .has(Post::categories, &news)
        .has(Post::tags, &tags)
        .create()
        .await?;

    let post = Post::query()
        .filter(Post::id.eq(post.id))
        .with((Post::categories, Post::tags))
        .first_or_fail()
        .await?;

    assert_eq!(ids(post.categories.iter().map(|category| category.id)), [news.id]);
    assert_eq!(
        ids(post.tags.iter().map(|tag| tag.id)),
        ids(tags.iter().map(|tag| tag.id))
    );

    Ok(())
}

#[laravel::test]
async fn syncing_tags_replaces_the_set(_app: Application) -> laravel::Result<()> {
    let [rust, laravel, cms] = <[Tag; 3]>::try_from(Tag::factory().count(3).create().await?).expect("three tags");
    let post = Post::factory().has(Post::tags, [&rust, &laravel]).create().await?;

    let changes = post.tags().sync([laravel.id, cms.id]).await?;

    assert_eq!(changes.attached, [cms.id]);
    assert_eq!(changes.detached, [rust.id]);
    assert_eq!(post.tags().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_category_lists_its_posts(_app: Application) -> laravel::Result<()> {
    let news = Category::factory().create().await?;
    Post::factory().count(2).has(Post::categories, &news).create().await?;
    Post::factory().create().await?;

    assert_eq!(news.posts().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_or_a_tag_removes_only_the_links(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let kept = Post::factory().has(Post::tags, &tag).create().await?;
    let deleted = Post::factory().has(Post::tags, &tag).create().await?;

    deleted.delete().await?;
    app.assert_database_count("post_tag", 1).await;

    tag.delete().await?;
    app.assert_database_count("post_tag", 0).await;
    Post::find_or_fail(kept.id).await?;

    Ok(())
}

fn ids(ids: impl Iterator<Item = u64>) -> Vec<u64> {
    let mut ids: Vec<u64> = ids.collect();
    ids.sort();
    ids
}
