use laravel::prelude::*;
use serde::Serialize;

use crate::support::markdown;

#[laravel::input]
#[validate(authenticated)]
pub struct PreviewRequest {
    #[serde(default)]
    #[validate(max_length(200_000))]
    content: String,
}

#[derive(Serialize)]
pub struct Preview {
    html: String,
}

/// Renders the editor's Markdown exactly as the public site will...
pub async fn store(Valid(form): Valid<PreviewRequest>) -> Json<Preview> {
    Json(Preview {
        html: markdown::render(&form.content),
    })
}
