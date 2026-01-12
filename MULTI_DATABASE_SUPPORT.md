# Multi-Database Support

This project now supports **MySQL**, **PostgreSQL**, and **SQLite** databases. The database type is automatically detected from the connection URL.

## Supported Databases

### MySQL/MariaDB
- **URL Format**: `mysql://user:password@host:port/database`
- **Example**: `mysql://bible:password123@localhost:3306/bible`
- **Also supports**: `mariadb://` prefix

### PostgreSQL
- **URL Format**: `postgres://user:password@host:port/database` or `postgresql://user:password@host:port/database`
- **Example**: `postgres://bible:password123@localhost:5432/bible`

### SQLite
- **URL Format**: `sqlite:///absolute/path/to/db.sqlite` or `sqlite:./relative/path/to/db.sqlite`
- **Examples**:
  - `sqlite:///var/lib/bibleengine/bible.db` (absolute path)
  - `sqlite:./bible.db` (relative path)
  - `sqlite://bible.db` (current directory)

## Implementation Details

### Database Detection

The application automatically detects the database type from the connection URL scheme:

```rust
pub enum DatabaseType {
    MySql,
    Postgres,
    Sqlite,
}
```

### Connection Pooling

All databases use sqlx's `AnyPool` which provides a unified interface:

```rust
use sqlx::{Any, Pool};

pub async fn create_pool(database_url: &str) -> Result<Pool<Any>>
```

### Usage in Handlers

Handlers access the database through `AppState`:

```rust
pub async fn handler(
    State(state): State<AppState>,
    // ...
) -> Result<Json<Response>> {
    // Access database via state.db
    let pool = &state.db;
    // Use sqlx queries with the pool
}
```

## Configuration

Set the `DATABASE_URL` environment variable with the appropriate format for your database:

```env
# MySQL
DATABASE_URL=mysql://user:password@localhost:3306/bible

# PostgreSQL
DATABASE_URL=postgres://user:password@localhost:5432/bible

# SQLite
DATABASE_URL=sqlite:///path/to/bible.db
```

## Database-Specific Notes

### MySQL/MariaDB
- Uses native TLS for secure connections
- Connection pooling: max 10 connections
- Supports UTF-8 (utf8mb4) encoding

### PostgreSQL
- Uses native TLS for secure connections
- Connection pooling: max 10 connections
- Full Unicode support

### SQLite
- File-based database (no network connection)
- Supports both absolute and relative paths
- WAL mode recommended for better concurrency
- Connection pooling: max 10 connections (though SQLite is single-writer)

## Migration from Single Database

If you're migrating from a MySQL-only setup:

1. **Update Cargo.toml**: Already includes all database features
2. **Update DATABASE_URL**: Change to your target database URL format
3. **Query Compatibility**: Most SQL queries work across databases, but:
   - SQLite has some limitations (e.g., no `RETURNING` clause in older versions)
   - PostgreSQL uses `$1, $2` parameter placeholders vs MySQL's `?`
   - sqlx handles these differences automatically when using `AnyPool`

## Testing Different Databases

You can test with different databases by changing the `DATABASE_URL`:

```bash
# Test with MySQL
DATABASE_URL=mysql://user:pass@localhost:3306/bible cargo run

# Test with PostgreSQL
DATABASE_URL=postgres://user:pass@localhost:5432/bible cargo run

# Test with SQLite
DATABASE_URL=sqlite:./test.db cargo run
```

## Benefits

1. **Flexibility**: Deploy to any supported database
2. **Development**: Use SQLite for local development, PostgreSQL/MySQL for production
3. **Migration**: Easy to switch between databases
4. **Testing**: Use in-memory SQLite for fast tests

## Limitations

- Some database-specific features may not be available across all databases
- SQL syntax differences are handled by sqlx, but complex queries may need adjustment
- Performance characteristics differ between databases (SQLite is single-writer)
