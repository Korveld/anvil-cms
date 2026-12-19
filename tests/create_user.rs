use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_the_first_admin(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("What is the user's name?", "Jane Doe")
        .expects_question("What is their email address?", " Jane@Example.com ")
        .expects_password("Choose a password", "correct-horse")
        .expects_choice("Which role?", Role::Admin)
        .await
        .assert_successful()
        .assert_error_output_contains("Created jane@example.com (admin).");

    let user = User::query()
        .filter(User::email.eq("jane@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "Jane Doe");
    assert_eq!(user.role, Role::Admin);
    assert!(laravel::hash::check("correct-horse", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn it_creates_users_with_other_roles(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("What is the user's name?", "Ed Itor")
        .expects_question("What is their email address?", "editor@example.com")
        .expects_password("Choose a password", "correct-horse")
        .expects_choice("Which role?", Role::Editor)
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("editor@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.role, Role::Editor);

    Ok(())
}

#[laravel::test]
async fn it_rejects_an_email_that_is_taken(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("jane@example.com"))
        .create()
        .await?;

    app.command("user:create")
        .expects_question("What is the user's name?", "Jane Doe")
        .expects_question("What is their email address?", "JANE@example.com")
        .expects_password("Choose a password", "correct-horse")
        .expects_choice("Which role?", Role::Admin)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("email");

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn it_rejects_a_short_password(app: Application) {
    app.command("user:create")
        .expects_question("What is the user's name?", "Jane Doe")
        .expects_question("What is their email address?", "jane@example.com")
        .expects_password("Choose a password", "short")
        .expects_choice("Which role?", Role::Admin)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("password");

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn it_rejects_an_invalid_email(app: Application) {
    app.command("user:create")
        .expects_question("What is the user's name?", "Jane Doe")
        .expects_question("What is their email address?", "not-an-email")
        .expects_password("Choose a password", "correct-horse")
        .expects_choice("Which role?", Role::Admin)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("email");

    app.assert_database_count("users", 0).await;
}
