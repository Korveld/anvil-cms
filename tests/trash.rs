use app::actions::{posts, publishing};
use app::models::{Post, Status};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_trash_empties_after_thirty_days(app: Application) -> laravel::Result<()> {
    let old = Post::factory()
        .state(|post, _| post.deleted_at(laravel::now() - 31.days()))
        .create()
        .await?;
    let recent = Post::factory()
        .state(|post, _| post.deleted_at(laravel::now() - 29.days()))
        .create()
        .await?;
    let live = Post::factory().create().await?;

    assert_eq!(posts::empty_trash(posts::TRASH_DAYS).await?, 1);

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;
    app.assert_model_exists(&live).await;

    Ok(())
}

#[laravel::test]
async fn trashed_posts_are_never_published_by_the_scheduler(app: Application) -> laravel::Result<()> {
    let post = Post::factory()
        .state(|post, _| {
            post.status(Status::Scheduled)
                .published_at(laravel::now() + 1.hour())
                .deleted_at(laravel::now())
        })
        .create()
        .await?;

    app.travel(2.hours());

    assert_eq!(publishing::publish_due().await?, 0);
    assert_eq!(Post::find_or_fail(post.id).await?.status, Status::Scheduled);

    Ok(())
}

#[laravel::test]
async fn a_summary_falls_back_to_the_start_of_the_content(_app: Application) -> laravel::Result<()> {
    let long = "word ".repeat(100);
    let post = Post::factory()
        .state(move |post, _| post.excerpt("").content(&long))
        .create()
        .await?;

    let summary = post.summary();
    assert!(summary.ends_with('…'));
    assert!(summary.chars().count() <= 161);

    let post = Post::factory()
        .state(|post, _| post.excerpt("  Short  and sweet. "))
        .create()
        .await?;
    assert_eq!(post.summary(), "Short and sweet.");

    Ok(())
}
