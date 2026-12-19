use laravel::auth::policy;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

pub struct TagPolicy;

/// Every role may pick tags for a post and add new ones in the editor; the admin list and changing it are for admins and editors...
#[policy]
impl TagPolicy {
    pub fn view_any(user: &User) -> bool {
        user.manages_content()
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, _tag: &Tag) -> bool {
        user.manages_content()
    }

    pub fn delete(user: &User, _tag: &Tag) -> bool {
        user.manages_content()
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        create!(Tag {
            name: fake.word(),
            slug: fake.unique().slug(),
        })
    }
}
