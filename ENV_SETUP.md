# Environment Variables Setup

Create a `.env` file in the project root with the following variables:

```env
ENVIRONMENT=development
# Database URL examples:
# MySQL/MariaDB: mysql://user:password@localhost:3306/bible
# PostgreSQL: postgres://user:password@localhost:5432/bible
# SQLite: sqlite:///path/to/bible.db or sqlite:./bible.db
DATABASE_URL=mysql://user:password@localhost:3306/bible
SECRET_KEY=your_secret_key_here
WIKI_BASE_URL=https://bible.world
CORS_ORIGINS=*
API_TITLE=BibleEngine API
API_VERSION=1.0.0
LOG_LEVEL=INFO
```

## Database URL Formats

### MySQL/MariaDB
```
mysql://username:password@hostname:port/database_name
```
Example:
```
mysql://bible:password123@localhost:3306/bible
```

### PostgreSQL
```
postgres://username:password@hostname:port/database_name
```
or
```
postgresql://username:password@hostname:port/database_name
```
Example:
```
postgres://bible:password123@localhost:5432/bible
```

### SQLite
```
sqlite:///absolute/path/to/database.db
```
or
```
sqlite:./relative/path/to/database.db
```
Example:
```
sqlite:///var/lib/bibleengine/bible.db
sqlite:./bible.db
```

## Notes

- The application automatically detects the database type from the URL scheme
- SQLite paths can be absolute (with `sqlite:///`) or relative (with `sqlite:`)
- For production, use strong passwords and secure connection strings
- Never commit the `.env` file to version control
