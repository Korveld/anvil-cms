use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::admin::media;
use crate::models::{MediaFolder, MediaFolderPolicy, User};

#[laravel::input]
#[validate(authorize(MediaFolderPolicy::create))]
pub struct StoreMediaFolder {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(exists(MediaFolder::id))]
    parent_id: Option<u64>,
}

/// Creates a folder, which is also a directory in the files' addresses...
pub async fn store(Valid(form): Valid<StoreMediaFolder>) -> laravel::Result<Redirect> {
    let name = actions::media::clean_name(&form.name);

    if name.is_empty() {
        invalid!(name => "The name needs at least one letter or number.");
    }

    if actions::media::folder_name_taken(form.parent_id, &name, None).await? {
        invalid!(name => "This folder already has a folder by that name.");
    }

    let parent = match form.parent_id {
        Some(id) => Some(MediaFolder::find_or_fail(id).await?),
        None => None,
    };

    let folder = actions::media::create_folder(parent.as_ref(), &name).await?;

    Ok(Redirect::to(media::folder_url(Some(folder.id))?).with("status", format!("Folder “{name}” created.")))
}

#[laravel::input]
#[validate(authorize(MediaFolderPolicy::update, route))]
pub struct UpdateMediaFolder {
    /// Not `name`, so its value and errors don't spill into the new-folder form on the same page...
    #[validate(required, max_length(100))]
    new_name: String,
}

/// Renames the folder, which changes the address of every file under it; the library warns about links in posts first...
pub async fn update(media_folder: MediaFolder, Valid(form): Valid<UpdateMediaFolder>) -> laravel::Result<Redirect> {
    let name = actions::media::clean_name(&form.new_name);

    if name.is_empty() {
        invalid!(new_name => "The name needs at least one letter or number.");
    }

    if actions::media::folder_name_taken(media_folder.parent_id, &name, Some(media_folder.id)).await? {
        invalid!(new_name => "The parent folder already has a folder by that name.");
    }

    let folder = actions::media::rename_folder(media_folder, &name).await?;

    Ok(Redirect::to(media::folder_url(Some(folder.id))?).with("status", format!("Folder renamed to “{name}”.")))
}

/// Deletes an empty folder; files would lose their addresses, so a folder with anything in it stays...
pub async fn destroy(Authenticated(user): Authenticated<User>, media_folder: MediaFolder) -> laravel::Result<Redirect> {
    user.authorize(MediaFolderPolicy::delete, &media_folder).await?;

    if !actions::media::folder_is_empty(&media_folder).await? {
        return Ok(Redirect::to(media::folder_url(Some(media_folder.id))?).with(
            "error",
            "Only an empty folder can be deleted. Move or delete what's in it first.",
        ));
    }

    let parent_id = media_folder.parent_id;

    actions::media::delete_folder(media_folder).await?;

    Ok(Redirect::to(media::folder_url(parent_id)?).with("status", "Folder deleted."))
}
