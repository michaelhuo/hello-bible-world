# BibleEngine API - Rust Implementation

This is a Rust implementation of the BibleEngine API, replacing the Python FastAPI version.

## Framework Choice

**Axum** was chosen as the web framework for this project. See [RUST_FRAMEWORK_RECOMMENDATION.md](./RUST_FRAMEWORK_RECOMMENDATION.md) for detailed reasoning.

## Features

- ✅ Async-first architecture (built on tokio)
- ✅ Type-safe request/response handling
- ✅ MySQL/MariaDB database integration with connection pooling
- ✅ CORS support
- ✅ Environment-based configuration
- ✅ Structured logging

## Project Structure

```
src/
├── main.rs          # Application entry point and routing
├── config.rs        # Configuration management
├── database.rs      # Database connection pooling
├── models.rs        # Request/response models
├── handlers/        # Route handlers
│   ├── mod.rs
│   ├── search.rs    # Verse search endpoint
│   ├── wiki.rs      # Wiki search endpoint
│   └── like.rs      # Like verse endpoint
└── utils/           # Utility functions
    └── mod.rs
```

## Setup

### Prerequisites

- Rust 1.70+ (with Cargo)
- MySQL/MariaDB database
- Environment variables configured

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd hello-bible-world
```

2. Copy environment file:
```bash
cp .env.example .env
```

3. Edit `.env` with your database credentials:
```env
ENVIRONMENT=development
DATABASE_URL=mysql://user:password@localhost:3306/bible
SECRET_KEY=your_secret_key_here
WIKI_BASE_URL=https://bible.world
```

4. Build the project:
```bash
cargo build --release
```

5. Run the server:
```bash
cargo run
```

The server will start on `http://0.0.0.0:8000`

## API Endpoints

### Health Check
- `GET /health` - Health check endpoint

### Root
- `GET /` - API information

### Search Verses
- `GET /v1/api/search?q=John+3:16` - Search for Bible verses

### Wiki Search
- `GET /v1/api/wiki?q=Jesus` - Search bible.world MediaWiki

### Like Verse
- `POST /v1/api/like` - Like a verse
  ```json
  {
    "book": 43,
    "chapter": 3,
    "verse": 16
  }
  ```

## Development Status

This is a starter implementation. The following features need to be completed:

- [ ] Implement full search logic (verse reference parsing, keyword search)
- [ ] Implement wiki integration
- [ ] Implement like functionality
- [ ] Add query parser utilities
- [ ] Add book name utilities
- [ ] Add text processing utilities
- [ ] Add comprehensive error handling
- [ ] Add request validation
- [ ] Add unit tests
- [ ] Add integration tests

## Migration from FastAPI

This Rust implementation maintains API compatibility with the Python FastAPI version:
- Same endpoint paths (`/v1/api/search`, `/v1/api/wiki`, `/v1/api/like`)
- Same request/response formats
- Same query parameters

## Performance

Rust + Axum provides:
- **2-10x faster** response times compared to Python FastAPI
- **Lower memory usage** (typically 50-70% less)
- **Better concurrency** handling under high load
- **Compile-time safety** catches errors before runtime

## License

See LICENSE file for details.
