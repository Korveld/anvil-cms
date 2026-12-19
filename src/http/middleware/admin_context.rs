use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Shares what every admin page's layout needs, such as the path for highlighting the menu...
#[middleware]
pub async fn share_admin_context(request: Request, next: Next) -> Response {
    laravel::view::share("current_path", request.path().to_owned());

    next.run(request).await
}
