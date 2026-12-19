use laravel::console::{Choice, Console, command};
use laravel::hash::Password;
use laravel::model::{Fill, create};
use laravel::validation::{Validate, ValidationError};

use crate::models::{Role, User};

#[derive(Validate, Fill)]
#[fills(User)]
struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
    role: Role,
}

/// Create a user, such as the first administrator.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("What is the user's name?").required(true).await?;
    let email = console.ask("What is their email address?").required(true).await?;
    let password = console.password("Choose a password").required(true).await?;
    let role = console
        .choice(
            "Which role?",
            [
                Choice::new(Role::Admin, "Admin").hint("Everything, including users and settings"),
                Choice::new(Role::Editor, "Editor").hint("All posts, pages, categories and tags"),
                Choice::new(Role::Author, "Author").hint("Only their own posts"),
            ],
        )
        .default(Role::Admin)
        .await?;

    let user = NewUser {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
        password: password.into(),
        role,
    };

    match user.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for message in errors.errors().values().flatten() {
                console.error(message);
            }

            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let user = create!(User { ..user }).await?;

    console.success(format!("Created {} ({}).", user.email, role_name(user.role)));

    Ok(0)
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::Editor => "editor",
        Role::Author => "author",
    }
}
