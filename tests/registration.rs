use laravel::testing::prelude::*;

#[laravel::test]
async fn there_is_no_public_registration(app: Application) {
    app.get("/register").await.assert_status(404);
    app.post("/register")
        .form([
            ("name", "Mallory"),
            ("email", "mallory@example.com"),
            ("password", "correct-horse"),
        ])
        .await
        .assert_status(404);
}
