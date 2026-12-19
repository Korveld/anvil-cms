use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_render_previews(app: Application) {
    app.post("/admin/previews")
        .json(json!({ "content": "# Hi" }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn previews_render_markdown_like_the_site(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.post("/admin/previews")
        .acting_as(&author)
        .json(json!({ "content": "# Hello\n\nSome **bold** text.\n\n<script>alert(1)</script>" }))
        .await
        .assert_ok()
        .assert_json_path("html", "<h1>Hello</h1>\n<p>Some <strong>bold</strong> text.</p>\n");

    Ok(())
}
