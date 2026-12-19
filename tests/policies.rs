use app::models::{Category, CategoryPolicy, Page, PagePolicy, Post, PostPolicy, Tag, TagPolicy, User, UserPolicy};
use laravel::testing::prelude::*;

struct Team {
    admin: User,
    editor: User,
    author: User,
}

async fn team() -> laravel::Result<Team> {
    Ok(Team {
        admin: User::factory().admin().create().await?,
        editor: User::factory().editor().create().await?,
        author: User::factory().create().await?,
    })
}

#[laravel::test]
async fn authors_manage_only_their_own_posts(_app: Application) -> laravel::Result<()> {
    let Team { author, .. } = team().await?;
    let own = Post::factory().for_(Post::author, &author).create().await?;
    let others = Post::factory().create().await?;

    assert!(author.can(PostPolicy::view_any, ()).await?);
    assert!(author.can(PostPolicy::create, ()).await?);

    for ability in [
        PostPolicy::view,
        PostPolicy::update,
        PostPolicy::publish,
        PostPolicy::delete,
    ] {
        assert!(author.can(ability, &own).await?);
        assert!(!author.can(ability, &others).await?);
    }

    Ok(())
}

#[laravel::test]
async fn editors_and_admins_manage_every_post(_app: Application) -> laravel::Result<()> {
    let Team { admin, editor, .. } = team().await?;
    let post = Post::factory().create().await?;

    for user in [&admin, &editor] {
        for ability in [
            PostPolicy::view,
            PostPolicy::update,
            PostPolicy::publish,
            PostPolicy::delete,
        ] {
            assert!(user.can(ability, &post).await?);
        }
    }

    Ok(())
}

#[laravel::test]
async fn only_editors_and_admins_manage_pages(_app: Application) -> laravel::Result<()> {
    let Team { admin, editor, author } = team().await?;
    let page = Page::factory().for_(Page::author, &author).create().await?;

    for (user, allowed) in [(&admin, true), (&editor, true), (&author, false)] {
        assert_eq!(user.can(PagePolicy::view_any, ()).await?, allowed);
        assert_eq!(user.can(PagePolicy::create, ()).await?, allowed);

        for ability in [
            PagePolicy::view,
            PagePolicy::update,
            PagePolicy::publish,
            PagePolicy::delete,
        ] {
            assert_eq!(user.can(ability, &page).await?, allowed);
        }
    }

    Ok(())
}

#[laravel::test]
async fn authors_may_pick_categories_but_not_change_them(_app: Application) -> laravel::Result<()> {
    let Team { admin, editor, author } = team().await?;
    let category = Category::factory().create().await?;

    for (user, allowed) in [(&admin, true), (&editor, true), (&author, false)] {
        assert_eq!(user.can(CategoryPolicy::view_any, ()).await?, allowed);
        assert_eq!(user.can(CategoryPolicy::create, ()).await?, allowed);
        assert_eq!(user.can(CategoryPolicy::update, &category).await?, allowed);
        assert_eq!(user.can(CategoryPolicy::delete, &category).await?, allowed);
    }

    Ok(())
}

#[laravel::test]
async fn authors_may_add_tags_but_not_change_existing_ones(_app: Application) -> laravel::Result<()> {
    let Team { admin, editor, author } = team().await?;
    let tag = Tag::factory().create().await?;

    for (user, allowed) in [(&admin, true), (&editor, true), (&author, false)] {
        assert_eq!(user.can(TagPolicy::view_any, ()).await?, allowed);
        assert!(user.can(TagPolicy::create, ()).await?);
        assert_eq!(user.can(TagPolicy::update, &tag).await?, allowed);
        assert_eq!(user.can(TagPolicy::delete, &tag).await?, allowed);
    }

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_users(_app: Application) -> laravel::Result<()> {
    let Team { admin, editor, author } = team().await?;

    assert!(admin.can(UserPolicy::view_any, ()).await?);
    assert!(admin.can(UserPolicy::create, ()).await?);

    for target in [&editor, &author] {
        assert!(admin.can(UserPolicy::update, target).await?);
        assert!(admin.can(UserPolicy::change_role, target).await?);
        assert!(admin.can(UserPolicy::delete, target).await?);
    }

    for user in [&editor, &author] {
        assert!(!user.can(UserPolicy::view_any, ()).await?);
        assert!(!user.can(UserPolicy::create, ()).await?);
        assert!(!user.can(UserPolicy::update, &admin).await?);
        assert!(!user.can(UserPolicy::change_role, &author).await?);
        assert!(!user.can(UserPolicy::delete, &author).await?);
    }

    Ok(())
}

#[laravel::test]
async fn admins_cannot_demote_or_delete_themselves(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    assert!(admin.can(UserPolicy::update, &admin).await?);
    assert!(!admin.can(UserPolicy::change_role, &admin).await?);
    assert!(!admin.can(UserPolicy::delete, &admin).await?);

    Ok(())
}
