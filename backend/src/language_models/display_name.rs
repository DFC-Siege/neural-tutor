use serde::{Deserialize, Serialize};

use crate::server::application_error::{ApplicationError, ApplicationResult};

const MAXIMUM_CHARACTERS: usize = 60;

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct DisplayName(String);

pub fn parse_display_name(name: Option<String>) -> ApplicationResult<Option<DisplayName>> {
    let name = name.unwrap_or_default().trim().to_owned();
    if name.chars().count() > MAXIMUM_CHARACTERS || name.contains('\0') {
        return Err(ApplicationError::InvalidInput(
            "Choose a name of at most 60 characters",
        ));
    }
    Ok((!name.is_empty()).then_some(DisplayName(name)))
}
