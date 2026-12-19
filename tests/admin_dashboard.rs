use app::models::{Media, Page, Post, Status, User};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_dashboard_counts_everyones_posts_for_editors(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    Post::factory()
        .published()
        .state(|post, _| post.published_at(laravel::now() - 1.day()))
        .count(2)
        .create()
        .await?;
    Post::factory()
        .published()
        .state(|post, _| post.published_at(laravel::now() - 30.days()))
        .create()
        .await?;
    Post::factory().count(3).create().await?;
    Post::factory()
        .state(|post, _| {
            post.title("Coming soon")
                .status(Status::Scheduled)
                .published_at(laravel::now() + 2.days())
        })
        .create()
        .await?;
    Post::factory()
        .state(|post, _| post.title("In the bin").deleted_at(laravel::now()))
        .create()
        .await?;

    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_view_is("admin.dashboard")
        .assert_see_text_in_order(&["Published posts", "3", "+2 this week"])
        .assert_see_text_in_order(&["Drafts", "3"])
        .assert_see_text_in_order(&["Scheduled", "1", "Next:"])
        .assert_dont_see_text("Counts and changes below are your own posts.");

    Ok(())
}

#[laravel::test]
async fn authors_see_only_their_own_numbers_and_changes(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    Post::factory()
        .for_(Post::author, &author)
        .state(|post, _| post.title("My draft"))
        .create()
        .await?;
    Post::factory()
        .count(4)
        .state(|post, _| post.title("Somebody else's"))
        .create()
        .await?;
    Page::factory().state(|page, _| page.title("About us")).create().await?;

    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see_text("Counts and changes below are your own posts.")
        .assert_see_text_in_order(&["Drafts", "1"])
        .assert_see_text("My draft")
        .assert_dont_see_text("Somebody else's")
        .assert_dont_see_text("About us")
        .assert_dont_see_text("Security");

    Ok(())
}

#[laravel::test]
async fn recent_changes_mix_posts_and_pages_newest_first(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    Post::factory()
        .state(|post, _| post.title("Older post").updated_at(laravel::now() - 2.days()))
        .create()
        .await?;
    Page::factory()
        .state(|page, _| page.title("Fresh page").updated_at(laravel::now() - 1.hour()))
        .create()
        .await?;
    let post = Post::factory()
        .published()
        .state(|post, _| post.title("Newest post"))
        .create()
        .await?;
    Page::factory()
        .state(|page, _| page.title("Binned page").deleted_at(laravel::now()))
        .create()
        .await?;

    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_see_text_in_order(&[
            "Recent changes",
            "Newest post",
            "Post",
            "Published",
            "Fresh page",
            "Page",
            "Draft",
            "Older post",
        ])
        .assert_see_html(&format!("/admin/posts/{}/edit", post.id))
        .assert_dont_see_text("Binned page");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_sums_up_the_media_library(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    Media::factory()
        .state(|media, _| media.size(1_048_576))
        .create()
        .await?;
    Media::factory().state(|media, _| media.size(524_288)).create().await?;

    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_see_text_in_order(&["Media", "1.5 MB", "2 files"]);

    Ok(())
}

#[laravel::test]
async fn admins_see_the_security_card(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let editor = User::factory().editor().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_see_text_in_order(&[
            "Security",
            "AnvilPress",
            concat!("v", env!("CARGO_PKG_VERSION")),
            "Admins",
            "1",
        ])
        .assert_see_text("You're the only admin.");
    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_dont_see_text("Security")
        .assert_dont_see_text("Admins");

    User::factory().admin().create().await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_see_text_in_order(&["Admins", "2"])
        .assert_dont_see_text("You're the only admin.");

    Ok(())
}

#[laravel::test]
async fn an_empty_site_invites_a_first_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&author)
        .await
        .assert_see_text("Nothing written yet.")
        .assert_see_text("Nothing waiting to go live.")
        .assert_see_text_in_order(&["Media", "0 B", "0 files"]);

    Ok(())
}
