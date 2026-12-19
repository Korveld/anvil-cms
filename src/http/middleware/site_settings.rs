use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::SiteSettings;

/// Shares the site's settings with every view as `site`: its name, description, language and time zone...
#[middleware]
pub async fn share_site_settings(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::view::share("site", SiteSettings::load().await?);

    Ok(next.run(request).await)
}
