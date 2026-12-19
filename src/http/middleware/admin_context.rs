use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Shares what every admin page's layout needs: the signed-in user and the path for highlighting the menu...
#[middleware]
pub async fn share_admin_context(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    laravel::view::share("current_user", user);
    laravel::view::share("current_path", request.path().to_owned());

    Ok(next.run(request).await)
}
