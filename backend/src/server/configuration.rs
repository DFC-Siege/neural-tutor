use std::{net::SocketAddr, path::PathBuf};

use clap::{Parser, Subcommand, ValueEnum, builder::NonEmptyStringValueParser};
use serde::Serialize;
use url::Url;

use super::encryption::EncryptionKey;

#[derive(Clone, Parser)]
pub struct Configuration {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[arg(long, env, hide_env_values = true)]
    pub database_url: String,

    #[arg(long, env, hide_env_values = true)]
    pub encryption_key: EncryptionKey,

    #[arg(long, env, default_value = "127.0.0.1:3000")]
    pub listen_address: SocketAddr,

    #[arg(long, env, default_value = "127.0.0.1:3001")]
    pub administration_listen_address: SocketAddr,

    #[arg(long, env, default_value = "../frontend/dist-administration")]
    pub administration_frontend_directory: PathBuf,

    #[arg(long, env, default_value = "../frontend/dist")]
    pub frontend_directory: PathBuf,

    #[arg(long, env, value_enum, default_value_t = SessionCookieSecurity::HttpsOnly)]
    pub session_cookie_security: SessionCookieSecurity,

    #[arg(long, env, value_enum, default_value_t = NetworkAccess::PublicOnly)]
    pub language_model_network_access: NetworkAccess,

    #[arg(long, env, value_enum, default_value_t = ClaudeCodeAccess::Disabled)]
    pub claude_code: ClaudeCodeAccess,

    #[arg(long, env, value_enum, default_value_t = AutomaticSources::Wikipedia)]
    pub automatic_sources: AutomaticSources,

    #[arg(long, env, default_value = "en")]
    pub wikipedia_language: String,

    #[arg(long, env)]
    pub speech_url: Option<Url>,

    #[arg(long, env, hide_env_values = true, value_parser = NonEmptyStringValueParser::new())]
    pub speech_api_key: Option<String>,

    #[arg(long, env, default_value = "kokoro", value_parser = NonEmptyStringValueParser::new())]
    pub speech_model: String,

    #[arg(long, env, value_parser = NonEmptyStringValueParser::new())]
    pub speech_voice: Option<String>,
}

#[derive(Clone, Subcommand)]
pub enum Command {
    CreateAdministrator { email: String },
    ResetAdministratorPassword { email: String },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SessionCookieSecurity {
    HttpsOnly,
    AllowHttp,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum NetworkAccess {
    PublicOnly,
    Unrestricted,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaudeCodeAccess {
    Enabled,
    Disabled,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AutomaticSources {
    Wikipedia,
    Disabled,
}
