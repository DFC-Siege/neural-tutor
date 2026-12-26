use serde::Deserialize;

use crate::server::application_error::{ApplicationError, ApplicationResult};

const MINIMUM_PASSWORD_LENGTH: usize = 12;
const MAXIMUM_PASSWORD_LENGTH: usize = 256;

#[derive(Deserialize)]
pub struct CredentialsRequest {
    email: String,
    password: String,
}

pub struct Credentials {
    pub email: EmailAddress,
    pub password: Password,
}

pub struct EmailAddress(String);

pub struct Password(String);

impl EmailAddress {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Password {
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl TryFrom<CredentialsRequest> for Credentials {
    type Error = ApplicationError;

    fn try_from(request: CredentialsRequest) -> ApplicationResult<Self> {
        let email = request.email.trim();
        let is_plausible_email = email
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty());
        if !is_plausible_email {
            return Err(ApplicationError::InvalidInput(
                "Enter a valid email address",
            ));
        }
        if !(MINIMUM_PASSWORD_LENGTH..=MAXIMUM_PASSWORD_LENGTH)
            .contains(&request.password.chars().count())
        {
            return Err(ApplicationError::InvalidInput(
                "Use a password of 12 to 256 characters",
            ));
        }
        Ok(Self {
            email: EmailAddress(email.to_owned()),
            password: Password(request.password),
        })
    }
}
