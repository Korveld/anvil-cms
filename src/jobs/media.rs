use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::Media;

/// Makes the resized copies of an uploaded image away from the upload request...
#[derive(Queueable)]
pub struct GenerateMediaSizes {
    pub media: Media,
}

#[job(name = "media.generate-sizes")]
impl GenerateMediaSizes {
    async fn handle(self) -> laravel::Result<()> {
        actions::media::generate_sizes(self.media).await?;

        Ok(())
    }
}
