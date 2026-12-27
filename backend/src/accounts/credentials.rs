use serde::Deserialize;

use crate::server::application_error::{ApplicationError, ApplicationResult};

const MINIMUM_PASSWORD_LENGTH: usize = 12;
const MAXIMUM_PASSWORD_LENGTH: usize = 256;

#[derive(Deserialize)]
pub struct CredentialsRequest {
    pub email: String,
    pub password: String,
}

pub struct Credentials {
    pub email: EmailAddress,
    pub password: Password,
}

pub struct EmailAddress(String);

#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl EmailAddress {
    pub fn parse(email: &str) -> ApplicationResult<Self> {
        let email = email.trim();
        let is_plausible_email = email
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty());
        is_plausible_email
            .then(|| Self(email.to_owned()))
            .ok_or(ApplicationError::InvalidInput(
                "Enter a valid email address",
            ))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Password {
    pub fn parse(password: String) -> ApplicationResult<Self> {
        let has_valid_length =
            (MINIMUM_PASSWORD_LENGTH..=MAXIMUM_PASSWORD_LENGTH).contains(&password.chars().count());
        has_valid_length
            .then_some(Self(password))
            .ok_or(ApplicationError::InvalidInput(
                "Use a password of 12 to 256 characters",
            ))
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl TryFrom<CredentialsRequest> for Credentials {
    type Error = ApplicationError;

    fn try_from(request: CredentialsRequest) -> ApplicationResult<Self> {
        Ok(Self {
            email: EmailAddress::parse(&request.email)?,
            password: Password::parse(request.password)?,
        })
    }
}
