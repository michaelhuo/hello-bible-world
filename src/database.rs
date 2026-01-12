use anyhow::{Context, Result};
use sqlx::{Any, Pool};

/// Database type detected from connection URL
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseType {
    MySql,
    Postgres,
    Sqlite,
}

impl DatabaseType {
    /// Detect database type from connection URL
    pub fn from_url(url: &str) -> Result<Self> {
        if url.starts_with("mysql://") || url.starts_with("mariadb://") {
            Ok(DatabaseType::MySql)
        } else if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            Ok(DatabaseType::Postgres)
        } else if url.starts_with("sqlite://") || url.starts_with("sqlite:") {
            Ok(DatabaseType::Sqlite)
        } else {
            anyhow::bail!(
                "Unsupported database URL scheme. Supported: mysql://, postgres://, sqlite://"
            )
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            DatabaseType::MySql => "MySQL",
            DatabaseType::Postgres => "PostgreSQL",
            DatabaseType::Sqlite => "SQLite",
        }
    }
}

/// Create a database connection pool for any supported database type
/// 
/// Supports:
/// - MySQL/MariaDB: `mysql://user:pass@host:port/db`
/// - PostgreSQL: `postgres://user:pass@host:port/db`
/// - SQLite: `sqlite://path/to/db.sqlite` or `sqlite:path/to/db.sqlite`
pub async fn create_pool(database_url: &str) -> Result<Pool<Any>> {
    let db_type = DatabaseType::from_url(database_url)?;
    
    tracing::info!("Connecting to {} database", db_type.as_str());
    
    // For SQLite, we need to handle the URL format differently
    let connection_url = if db_type == DatabaseType::Sqlite {
        // sqlx expects sqlite:// prefix, but also accepts sqlite:
        // Convert sqlite: to sqlite:// if needed
        if database_url.starts_with("sqlite:") && !database_url.starts_with("sqlite://") {
            database_url.replace("sqlite:", "sqlite://")
        } else {
            database_url.to_string()
        }
    } else {
        database_url.to_string()
    };
    
    let pool = sqlx::any::AnyPoolOptions::new()
        .max_connections(10)
        .connect(&connection_url)
        .await
        .with_context(|| format!("Failed to connect to {} database", db_type.as_str()))?;
    
    tracing::info!("Successfully connected to {} database", db_type.as_str());
    
    Ok(pool)
}

/// Get the database type from a connection URL (for informational purposes)
pub fn get_database_type(database_url: &str) -> Result<DatabaseType> {
    DatabaseType::from_url(database_url)
}
