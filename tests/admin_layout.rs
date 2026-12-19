use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_renders_in_the_admin_layout(app: Application) {
    app.get("/admin")
        .await
        .assert_ok()
        .assert_view_is("admin.dashboard")
        .assert_see_html(r#"<meta name="csrf-token""#)
        .assert_see_html(r#"aria-current="page""#)
        .assert_see_text("Dashboard")
        .assert_see_text(concat!("v", env!("CARGO_PKG_VERSION")));
}

#[laravel::test]
async fn the_styleguide_shows_every_component(app: Application) {
    app.get("/admin/styleguide")
        .await
        .assert_ok()
        .assert_view_is("admin.styleguide")
        .assert_see_text("Colours")
        .assert_see_text("Buttons")
        .assert_see_text("Form fields")
        .assert_see_text("The slug may only contain letters, numbers and dashes.")
        .assert_see_text("Table and pagination")
        .assert_see_text("Delete this post?")
        .assert_see_html(r#"aria-current="page""#);
}

#[laravel::test]
async fn the_styleguide_serves_an_htmx_fragment(app: Application) {
    app.get("/admin/styleguide?fragment=server_time")
        .await
        .assert_ok()
        .assert_see_text("Rendered at")
        .assert_dont_see_html("<html");
}
