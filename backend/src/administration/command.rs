use std::io::{IsTerminal, stdin};

use anyhow::bail;
use sqlx::PgPool;

use super::administrator::{
    AdministratorChange, AdministratorInsertion, insert_administrator,
    replace_administrator_password,
};
use crate::accounts::{
    credentials::{Credentials, CredentialsRequest, EmailAddress, Password},
    password::hash_password,
};

pub async fn create_administrator(database: &PgPool, email: String) -> anyhow::Result<()> {
    let password = read_password()?;
    let Credentials { email, password } = CredentialsRequest { email, password }.try_into()?;
    let password_hash = hash_password(password).await?;
    match insert_administrator(database, &email, &password_hash).await? {
        AdministratorInsertion::Inserted => println!("The administrator can now log in"),
        AdministratorInsertion::EmailAlreadyRegistered => {
            bail!("an administrator with this email already exists")
        }
    }
    Ok(())
}

pub async fn reset_administrator_password(database: &PgPool, email: String) -> anyhow::Result<()> {
    let email = EmailAddress::parse(&email)?;
    let password_hash = hash_password(Password::parse(read_password()?)?).await?;
    match replace_administrator_password(database, &email, &password_hash).await? {
        AdministratorChange::Changed => println!("The administrator can log in again"),
        AdministratorChange::NotFound => bail!("no administrator has this email"),
    }
    Ok(())
}

fn read_password() -> std::io::Result<String> {
    if stdin().is_terminal() {
        return rpassword::prompt_password("Password (at least 12 characters): ");
    }
    let mut password = String::new();
    stdin().read_line(&mut password)?;
    Ok(password.trim_end_matches(['\r', '\n']).to_owned())
}
