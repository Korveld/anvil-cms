use app::actions::publishing;
use app::models::{Page, Post, Status};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn scheduled_posts_are_published_once_their_date_comes(app: Application) -> laravel::Result<()> {
    let post = Post::factory()
        .state(|post, _| post.status(Status::Scheduled).published_at(laravel::now() + 2.hours()))
        .create()
        .await?;

    assert_eq!(publishing::publish_due().await?, 0);
    assert_eq!(Post::find_or_fail(post.id).await?.status, Status::Scheduled);
    assert_eq!(Post::query().filter(Post::published()).count().await?, 0);

    app.travel(3.hours());

    assert_eq!(publishing::publish_due().await?, 1);
    assert_eq!(Post::find_or_fail(post.id).await?.status, Status::Published);
    assert_eq!(Post::query().filter(Post::published()).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn scheduled_pages_are_published_too(app: Application) -> laravel::Result<()> {
    let page = Page::factory()
        .state(|page, _| page.status(Status::Scheduled).published_at(laravel::now() + 1.hour()))
        .create()
        .await?;

    app.travel(2.hours());
    publishing::publish_due().await?;

    assert_eq!(Page::find_or_fail(page.id).await?.status, Status::Published);

    Ok(())
}

#[laravel::test]
async fn drafts_and_published_posts_are_left_alone(app: Application) -> laravel::Result<()> {
    let draft = Post::factory()
        .state(|post, _| post.published_at(laravel::now() - 1.hour()))
        .create()
        .await?;
    let published = Post::factory().published().create().await?;

    app.travel(1.minute());

    assert_eq!(publishing::publish_due().await?, 0);
    assert_eq!(Post::find_or_fail(draft.id).await?.status, Status::Draft);
    assert_eq!(Post::find_or_fail(published.id).await?.updated_at, published.updated_at);

    Ok(())
}
