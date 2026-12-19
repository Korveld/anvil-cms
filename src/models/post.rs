use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Category, Tag, User};

#[model]
pub struct Post {
    pub id: u64,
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
    pub author: BelongsTo<User>,
    #[belongs_to_many]
    pub categories: BelongsToMany<Category>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

/// Publication status shared by posts and pages; `Scheduled` waits for its `published_at`...
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Scheduled,
    Published,
}

impl Post {
    pub fn published() -> Condition {
        Post::status.eq(Status::Published) & Post::published_at.le(laravel::now())
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            author: User::factory(),
            title: fake.sentence(),
            slug: fake.unique().slug(),
            content: fake.paragraphs(3),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, fake| post.status(Status::Published).published_at(fake.past(30.days())))
    }

    pub fn scheduled(self) -> Self {
        self.state(|post, fake| post.status(Status::Scheduled).published_at(fake.future(7.days())))
    }
}
