use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

/// The signed-in user's own account, for every role...
pub async fn edit(Authenticated(user): Authenticated<User>) -> View {
    view("admin.profile.edit", data! { profile => user })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: form.name.trim(),
        email: &form.email,
    })
    .await?;

    Ok(redirect!(edit).with("status", "Profile saved."))
}
