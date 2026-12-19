use app::models::{Page, Status};
use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_form_a_hierarchy(_app: Application) -> laravel::Result<()> {
    let about = Page::factory().create().await?;
    let team = Page::factory().for_(Page::parent, &about).create().await?;

    let about = Page::query()
        .filter(Page::id.eq(about.id))
        .with(Page::children)
        .first_or_fail()
        .await?;
    let team = Page::query()
        .filter(Page::id.eq(team.id))
        .with(Page::parent)
        .first_or_fail()
        .await?;

    assert_eq!(about.children.iter().map(|page| page.id).collect::<Vec<_>>(), [team.id]);
    assert_eq!(team.parent.as_ref().map(|page| page.id), Some(about.id));

    Ok(())
}

#[laravel::test]
async fn deleting_a_parent_page_keeps_its_children(_app: Application) -> laravel::Result<()> {
    let about = Page::factory().create().await?;
    let team = Page::factory().for_(Page::parent, &about).create().await?;

    about.delete().await?;

    let team = Page::find_or_fail(team.id).await?;
    assert_eq!(team.parent_id, None);

    Ok(())
}

#[laravel::test]
async fn only_published_pages_are_visible(_app: Application) -> laravel::Result<()> {
    let visible = Page::factory().published().create().await?;
    let draft = Page::factory().create().await?;

    assert_eq!(draft.status, Status::Draft);

    let pages = Page::query().filter(Page::published()).get().await?;
    assert_eq!(pages.iter().map(|page| page.id).collect::<Vec<_>>(), [visible.id]);

    Ok(())
}

#[laravel::test]
async fn children_of_different_parents_may_share_a_slug(_app: Application) -> laravel::Result<()> {
    let company = Page::factory().create().await?;
    let projects = Page::factory().create().await?;

    for parent in [&company, &projects] {
        Page::factory()
            .for_(Page::parent, parent)
            .state(|page, _| page.slug("team"))
            .create()
            .await?;
    }

    assert_eq!(Page::query().filter(Page::slug.eq("team")).count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn siblings_may_not_share_a_slug(_app: Application) -> laravel::Result<()> {
    let company = Page::factory().create().await?;
    let team = Page::factory()
        .for_(Page::parent, &company)
        .state(|page, _| page.slug("team"));
    team.clone().create().await?;

    assert!(team.create().await.is_err());

    Ok(())
}

#[laravel::test]
async fn root_pages_may_not_share_a_slug(_app: Application) -> laravel::Result<()> {
    let about = Page::factory().state(|page, _| page.slug("about"));
    about.clone().create().await?;

    assert!(about.create().await.is_err());

    Ok(())
}
