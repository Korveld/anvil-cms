use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

/// Uploads keep their names and folders, so the site serves them as they are at `/media/...`; the resized copies
/// live on their own disk so a generated name can never clash with an uploaded one...
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk("media", LocalDisk::new("storage/app/media").mount("/media").public());
    filesystems.add_disk(
        "media-sizes",
        LocalDisk::new("storage/app/media-sizes").mount("/media-sizes").public(),
    );

    filesystems
}
