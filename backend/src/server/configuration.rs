use std::{net::SocketAddr, path::PathBuf};

use clap::{Parser, ValueEnum};

use super::encryption::EncryptionKey;

#[derive(Clone, Parser)]
pub struct Configuration {
    #[arg(long, env, hide_env_values = true)]
    pub database_url: String,

    #[arg(long, env, hide_env_values = true)]
    pub encryption_key: EncryptionKey,

    #[arg(long, env, default_value = "127.0.0.1:3000")]
    pub listen_address: SocketAddr,

    #[arg(long, env, default_value = "../frontend/dist")]
    pub frontend_directory: PathBuf,

    #[arg(long, env, value_enum, default_value_t = SessionCookieSecurity::HttpsOnly)]
    pub session_cookie_security: SessionCookieSecurity,

    #[arg(long, env, value_enum, default_value_t = LanguageModelNetworkAccess::PublicOnly)]
    pub language_model_network_access: LanguageModelNetworkAccess,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SessionCookieSecurity {
    HttpsOnly,
    AllowHttp,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LanguageModelNetworkAccess {
    PublicOnly,
    Unrestricted,
}
