use laravel::auth::policy;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

pub struct CategoryPolicy;

/// Every role may pick categories for a post in the editor; the admin list and changing it are for admins and editors...
#[policy]
impl CategoryPolicy {
    pub fn view_any(user: &User) -> bool {
        user.manages_content()
    }

    pub fn create(user: &User) -> bool {
        user.manages_content()
    }

    pub fn update(user: &User, _category: &Category) -> bool {
        user.manages_content()
    }

    pub fn delete(user: &User, _category: &Category) -> bool {
        user.manages_content()
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.word(),
            slug: fake.unique().slug(),
        })
    }
}
