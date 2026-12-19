use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{CategoryPolicy, PagePolicy, SettingsPolicy, User, UserPolicy};

/// Shares what every admin page's layout needs: the signed-in user, the menu items their role may open and the path for highlighting the menu...
#[middleware]
pub async fn share_admin_context(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    let (can_manage_pages, can_manage_terms, can_manage_users, can_manage_settings) = match &user {
        Some(user) => (
            user.can(PagePolicy::view_any, ()).await?,
            user.can(CategoryPolicy::view_any, ()).await?,
            user.can(UserPolicy::view_any, ()).await?,
            user.can(SettingsPolicy::manage, ()).await?,
        ),
        None => (false, false, false, false),
    };

    laravel::view::share("current_user", user);
    laravel::view::share("can_manage_pages", can_manage_pages);
    laravel::view::share("can_manage_terms", can_manage_terms);
    laravel::view::share("can_manage_users", can_manage_users);
    laravel::view::share("can_manage_settings", can_manage_settings);
    laravel::view::share("current_path", request.path().to_owned());

    Ok(next.run(request).await)
}
