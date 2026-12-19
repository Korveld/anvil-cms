use laravel::db;
use laravel::model::update;
use serde::Serialize;

use crate::models::{Media, Page, Post, User};

/// What a user has written or uploaded, trashed posts and pages included, all of which keeps them from being deleted...
#[derive(Clone, Copy, Serialize)]
pub struct Authored {
    pub posts: u64,
    pub pages: u64,
    pub media: u64,
}

impl Authored {
    pub fn is_empty(&self) -> bool {
        self.posts + self.pages + self.media == 0
    }
}

pub async fn authored(user: &User) -> laravel::Result<Authored> {
    Ok(Authored {
        posts: Post::query().filter(Post::author_id.eq(user.id)).count().await?,
        pages: Page::query().filter(Page::author_id.eq(user.id)).count().await?,
        media: Media::query().filter(Media::author_id.eq(user.id)).count().await?,
    })
}

/// Deletes the user, first giving their posts, pages and files to `heir`, as WordPress offers...
pub async fn delete(user: User, heir: Option<&User>) -> laravel::Result<()> {
    let heir_id = heir.map(|heir| heir.id);

    db::transaction(async |_| {
        if let Some(heir_id) = heir_id {
            update!(Post::query().filter(Post::author_id.eq(user.id)) { author_id: heir_id }).await?;
            update!(Page::query().filter(Page::author_id.eq(user.id)) { author_id: heir_id }).await?;
            update!(Media::query().filter(Media::author_id.eq(user.id)) { author_id: heir_id }).await?;
        }

        user.delete().await?;

        Ok(())
    })
    .await
}
