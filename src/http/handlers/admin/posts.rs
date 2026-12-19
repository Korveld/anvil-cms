use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

use crate::actions;
use crate::models::{Category, Post, PostPolicy, Status, Tag, User};

#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    status: Option<Status>,
    author: Option<u64>,
    #[validate(max_length(100))]
    search: Option<String>,
    #[default]
    trashed: bool,
}

#[laravel::input]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    content: Option<String>,
    #[validate(max_length(1000))]
    excerpt: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Category::id)))]
    category_ids: Vec<u64>,
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(Tag::id)))]
    tag_ids: Vec<u64>,
    #[validate(max_length(500))]
    new_tags: Option<String>,
}

#[laravel::input]
#[validate(authorize(PostPolicy::update, route))]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    content: Option<String>,
    #[validate(max_length(1000))]
    excerpt: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Category::id)))]
    category_ids: Vec<u64>,
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(Tag::id)))]
    tag_ids: Vec<u64>,
    #[validate(max_length(500))]
    new_tags: Option<String>,
}

/// Lists posts, or the trash with `?trashed=true`; htmx filter requests get only the results block...
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<View> {
    user.authorize(PostPolicy::view_any, ()).await?;

    let filters: PostFilters = request.query().await?;

    let author = if user.manages_content() {
        filters.author
    } else {
        Some(user.id)
    };

    let posts = Post::query()
        .filter(if filters.trashed {
            Post::trashed()
        } else {
            Post::not_trashed()
        })
        .filter(filters.status.map(|status| Post::status.eq(status)))
        .filter(author.map(|id| Post::author_id.eq(id)))
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| Post::title.like(contains_pattern(search))),
        )
        .with(Post::author)
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .paginate(20)
        .await?
        .appends(&filters);

    let authors: Vec<(u64, String)> = if user.manages_content() {
        User::query()
            .order_by(User::name)
            .get()
            .await?
            .into_iter()
            .map(|author| (author.id, author.name))
            .collect()
    } else {
        Vec::new()
    };

    let trash_count = Post::query()
        .filter(Post::trashed())
        .filter(author.map(|id| Post::author_id.eq(id)))
        .count()
        .await?;

    let partial = request.header("hx-target") == Some("results");

    let trash_days = actions::posts::TRASH_DAYS;

    Ok(view(
        "admin.posts.index",
        data! { posts, authors, filters, trash_count, trash_days },
    )
    .fragment_if(partial, "results"))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    user.authorize(PostPolicy::create, ()).await?;

    form_view(None, Vec::new(), Vec::new()).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let slug = slug_for(form.slug.as_deref(), &form.title, None).await?;

    let post = db::transaction(async |_| {
        let post = create!(Post {
            author: &user,
            title: &form.title,
            slug: &slug,
            content: form.content.as_deref().unwrap_or_default(),
            excerpt: form.excerpt.as_deref().unwrap_or_default(),
        })
        .await?;

        actions::posts::sync_terms(
            &post,
            &form.category_ids,
            &form.tag_ids,
            form.new_tags.as_deref().unwrap_or_default(),
        )
        .await?;

        Ok(post)
    })
    .await?;

    Ok(redirect!(edit, &post).with("status", "Draft saved."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<View> {
    user.authorize(PostPolicy::update, &post).await?;

    let category_ids = post
        .categories()
        .get()
        .await?
        .into_iter()
        .map(|category| category.id)
        .collect();
    let tag_ids = post.tags().get().await?.into_iter().map(|tag| tag.id).collect();

    form_view(Some(post), category_ids, tag_ids).await
}

pub async fn update(mut post: Post, Valid(form): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    if post.is_trashed() {
        return Ok(redirect!(edit, &post).with("error", "Restore the post before editing it."));
    }

    let slug = slug_for(form.slug.as_deref(), &form.title, Some(post.id)).await?;

    db::transaction(async |_| {
        update!(post {
            title: &form.title,
            slug: &slug,
            content: form.content.as_deref().unwrap_or_default(),
            excerpt: form.excerpt.as_deref().unwrap_or_default(),
        })
        .await?;

        actions::posts::sync_terms(
            &post,
            &form.category_ids,
            &form.tag_ids,
            form.new_tags.as_deref().unwrap_or_default(),
        )
        .await
    })
    .await?;

    Ok(redirect!(edit, &post).with("status", "Post saved."))
}

/// Moves the post to the trash; `trashed_posts::destroy` deletes it for good...
pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    actions::posts::trash(post).await?;

    Ok(redirect!(index).with("status", "Post moved to the trash."))
}

async fn form_view(post: Option<Post>, category_ids: Vec<u64>, tag_ids: Vec<u64>) -> laravel::Result<View> {
    let category_options: Vec<(u64, String)> = Category::query()
        .order_by(Category::name)
        .get()
        .await?
        .into_iter()
        .map(|category| (category.id, category.name))
        .collect();
    let tag_options: Vec<(u64, String)> = Tag::query()
        .order_by(Tag::name)
        .get()
        .await?
        .into_iter()
        .map(|tag| (tag.id, tag.name))
        .collect();

    let trash_days = actions::posts::TRASH_DAYS;

    Ok(view(
        "admin.posts.form",
        data! { post, category_options, tag_options, category_ids, tag_ids, trash_days },
    ))
}

/// A slug the author typed must be free; without one, the title's slug gets a numeric suffix when taken...
async fn slug_for(typed: Option<&str>, title: &str, except: Option<u64>) -> laravel::Result<String> {
    let Some(typed) = typed.filter(|slug| !slug.trim().is_empty()) else {
        return actions::posts::unique_slug(title, except).await;
    };

    let slug = typed.slug();

    if slug.is_empty() {
        invalid!(slug => "The slug needs at least one letter or number.");
    }

    if actions::posts::slug_taken(&slug, except).await? {
        invalid!(slug => "Another post already uses this slug.");
    }

    Ok(slug)
}

fn contains_pattern(search: &str) -> String {
    let escaped = search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

    format!("%{escaped}%")
}
