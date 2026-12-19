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
