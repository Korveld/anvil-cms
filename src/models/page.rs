use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Status, User};

#[model]
pub struct Page {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub author_id: u64,
    pub title: String,
    pub slug: String,
    #[default]
    pub content: String,
    #[default]
    pub status: Status,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub parent: BelongsTo<Option<Page>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Page>,
    #[belongs_to]
    pub author: BelongsTo<User>,
}

impl Page {
    pub fn published() -> Condition {
        Page::status.eq(Status::Published) & Page::published_at.le(laravel::now())
    }
}

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    pub fn view_any(user: &User) -> bool {
        user.manages_content()
    }

    pub fn view(user: &User, _page: &Page) -> bool {
        user.manages_content()
    }

    pub fn create(user: &User) -> bool {
        user.manages_content()
    }

    pub fn update(user: &User, _page: &Page) -> bool {
        user.manages_content()
    }

    pub fn publish(user: &User, _page: &Page) -> bool {
        user.manages_content()
    }

    pub fn delete(user: &User, _page: &Page) -> bool {
        user.manages_content()
    }
}

#[factory(Page)]
pub struct PageFactory;

impl PageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Page> {
        create!(Page {
            author: User::factory(),
            title: fake.words(2),
            slug: fake.unique().slug(),
            content: fake.paragraphs(3),
        })
    }

    pub fn published(self) -> Self {
        self.state(|page, fake| page.status(Status::Published).published_at(fake.past(30.days())))
    }
}
