use std::env;

use once_cell::sync::Lazy;

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub log_level: tracing::Level,
}

pub struct Config {
    pub server: ServerConfig,
}

impl Config {
    fn get() -> Config {
        let level = match env::var("DEBUG_LOG").as_deref() {
            Ok("1") | Ok("true") => tracing::Level::DEBUG,
            _ => tracing::Level::INFO,
        };

        Config {
            server: ServerConfig {
                host: env::var("DVR_HOST").unwrap_or("127.0.0.1".to_string()),
                port: env::var("DVR_PORT").unwrap_or("4800".to_string()).parse().unwrap_or(3000),
                log_level: level,
            },
        }
    }
}

pub static CONFIG: Lazy<Config> = Lazy::new(Config::get);
