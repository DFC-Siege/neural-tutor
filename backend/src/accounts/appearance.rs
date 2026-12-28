use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};

use super::user::UserId;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    color_choice: ColorChoice,
    rounding_in_rem: f64,
    spacing_in_rem: f64,
    font_family: FontFamily,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "source", rename_all = "camelCase")]
enum ColorChoice {
    System,
    #[serde(rename_all = "camelCase")]
    Preset {
        preset_name: PresetName,
    },
    Custom {
        colors: Box<ThemeColors>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ThemeColors {
    background: HexColor,
    surface: HexColor,
    content: HexColor,
    muted: HexColor,
    border: HexColor,
    accent: HexColor,
    on_accent: HexColor,
    error: HexColor,
    highlight: HexColor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String")]
struct PresetName(String);

impl TryFrom<String> for PresetName {
    type Error = &'static str;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let is_valid = name.chars().count() <= 100 && !name.contains(char::is_control);
        is_valid
            .then_some(Self(name))
            .ok_or("Use a theme name of at most 100 characters")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String")]
struct HexColor(String);

impl TryFrom<String> for HexColor {
    type Error = &'static str;

    fn try_from(color: String) -> Result<Self, Self::Error> {
        let is_valid = color.strip_prefix('#').is_some_and(|digits| {
            digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit())
        });
        is_valid
            .then_some(Self(color))
            .ok_or("Use a color such as #112233")
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
enum FontFamily {
    System,
    Serif,
    Rounded,
    Monospace,
}

pub async fn save_appearance(
    database: &PgPool,
    user_id: UserId,
    appearance: Appearance,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET appearance = $2 WHERE id = $1",
        user_id.0,
        Json(appearance) as Json<Appearance>,
    )
    .execute(database)
    .await?;
    Ok(())
}
