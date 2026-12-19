mod create_user;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(publish_due)
        .name("publish-due")
        .every_minute()
        .without_overlapping();
}

async fn publish_due() -> laravel::Result<()> {
    actions::publishing::publish_due().await?;

    Ok(())
}
