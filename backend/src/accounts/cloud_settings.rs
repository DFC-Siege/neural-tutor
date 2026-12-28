use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};

use super::user::UserId;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSettings {
    space: SliderPosition,
    push_between_groups: SliderPosition,
    push_between_unrelated: SliderPosition,
    pull_between_related: SliderPosition,
    hold_groups_together: SliderPosition,
    movement: SliderPosition,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "u8")]
struct SliderPosition(u8);

impl TryFrom<u8> for SliderPosition {
    type Error = &'static str;

    fn try_from(position: u8) -> Result<Self, Self::Error> {
        (position <= 100)
            .then_some(Self(position))
            .ok_or("Use a position from 0 to 100")
    }
}

pub async fn save_cloud_settings(
    database: &PgPool,
    user_id: UserId,
    settings: CloudSettings,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET cloud_settings = $2 WHERE id = $1",
        user_id.0,
        Json(settings) as Json<CloudSettings>,
    )
    .execute(database)
    .await?;
    Ok(())
}
