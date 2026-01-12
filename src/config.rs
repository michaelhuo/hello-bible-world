use anyhow::Result;
use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub environment: String,
    pub database_url: String,
    pub secret_key: String,
    pub wiki_base_url: String,
    pub cors_origins: String,
    pub api_title: String,
    pub api_version: String,
    pub log_level: String,
}

impl Settings {
    pub fn new() -> Result<Self> {
        let _settings = config::Config::builder()
            .add_source(config::Environment::default())
            .build()?;

        Ok(Settings {
            environment: env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL environment variable is required"),
            secret_key: env::var("SECRET_KEY").expect("SECRET_KEY environment variable is required"),
            wiki_base_url: env::var("WIKI_BASE_URL")
                .unwrap_or_else(|_| "https://bible.world".to_string()),
            cors_origins: env::var("CORS_ORIGINS").unwrap_or_else(|_| "*".to_string()),
            api_title: env::var("API_TITLE").unwrap_or_else(|_| "BibleEngine API".to_string()),
            api_version: env::var("API_VERSION").unwrap_or_else(|_| "1.0.0".to_string()),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "INFO".to_string()),
        })
    }

    pub fn is_production(&self) -> bool {
        self.environment.to_lowercase() == "production"
    }

    pub fn is_development(&self) -> bool {
        self.environment.to_lowercase() == "development"
    }

    pub fn allowed_origins(&self) -> Vec<String> {
        if self.cors_origins == "*" {
            return vec!["*".to_string()];
        }
        self.cors_origins
            .split(',')
            .map(|s| s.trim().to_string())
            .collect()
    }
}
