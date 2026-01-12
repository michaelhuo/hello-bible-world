# Implementation Guide: FastAPI to Rust Migration

## Summary

This document provides a complete guide for migrating the BibleEngine API from Python FastAPI to Rust using **Axum**.

## Framework Selection: Axum

**Axum** was selected as the best replacement for FastAPI because:

1. **Async-First Design**: Built on tokio, perfect for I/O-bound operations
2. **Similar Ergonomics**: Handler functions and extractors feel similar to FastAPI
3. **Excellent Performance**: 2-10x faster than FastAPI
4. **Type Safety**: Compile-time guarantees similar to Pydantic
5. **Strong Ecosystem**: Works seamlessly with sqlx, tower middleware, etc.

## Project Structure

```
hello-bible-world/
├── Cargo.toml              # Dependencies and project config
├── src/
│   ├── main.rs            # Application entry, routing setup
│   ├── config.rs          # Configuration management
│   ├── database.rs        # Database connection pooling
│   ├── models.rs          # Request/response models (like Pydantic)
│   ├── handlers/          # Route handlers (like FastAPI routers)
│   │   ├── mod.rs
│   │   ├── search.rs      # /v1/api/search endpoint
│   │   ├── wiki.rs        # /v1/api/wiki endpoint
│   │   └── like.rs        # /v1/api/like endpoint
│   └── utils/             # Utility functions
│       └── mod.rs
├── .env.example           # Environment variable template
├── README.md              # Project documentation
├── RUST_FRAMEWORK_RECOMMENDATION.md  # Framework comparison
└── IMPLEMENTATION_GUIDE.md # This file
```

## Key Dependencies

### Core Framework
- **axum** (0.7): Web framework
- **tokio** (1.x): Async runtime
- **tower-http** (0.5): Middleware (CORS, logging, etc.)

### Database
- **sqlx** (0.7): Async SQL toolkit with compile-time query checking
  - Features: `mysql`, `runtime-tokio-native-tls`, `chrono`

### Serialization
- **serde** (1.0): JSON serialization/deserialization
- **serde_json** (1.0): JSON support

### HTTP Client
- **reqwest** (0.11): For wiki API calls (replaces httpx)

### Configuration
- **dotenv** (0.15): Environment variable loading
- **config** (0.14): Configuration management

### Error Handling
- **anyhow** (1.0): Error handling
- **thiserror** (1.0): Custom error types

### Validation
- **validator** (0.18): Request validation (similar to Pydantic validators)

## Code Comparison

### FastAPI (Python) vs Axum (Rust)

#### Route Definition

**FastAPI:**
```python
@router.get("/search")
async def search_verses(q: str = Query(...)):
    # handler logic
    return SearchResponse(data=results)
```

**Axum:**
```rust
pub async fn search_verses(
    State(pool): State<MySqlPool>,
    Query(params): Query<SearchParams>,
) -> Json<SearchResponse> {
    // handler logic
    Json(SearchResponse { data: results })
}
```

#### Database Queries

**FastAPI (aiomysql):**
```python
rows = await db.fetch_all(query, book_id, chapter, verse)
```

**Axum (sqlx):**
```rust
let rows = sqlx::query_as!(Verse, query)
    .bind(book_id)
    .bind(chapter)
    .bind(verse)
    .fetch_all(&pool)
    .await?;
```

#### Request Models

**FastAPI (Pydantic):**
```python
class LikeRequest(BaseModel):
    book: int = Field(..., ge=1, le=66)
    chapter: int = Field(..., ge=1)
    verse: int = Field(..., ge=1)
```

**Axum (serde + validator):**
```rust
#[derive(Debug, Deserialize, validator::Validate)]
pub struct LikeRequest {
    #[validate(range(min = 1, max = 66))]
    pub book: i32,
    #[validate(range(min = 1))]
    pub chapter: i32,
    #[validate(range(min = 1))]
    pub verse: i32,
}
```

## Migration Steps

### Phase 1: Basic Setup ✅ (Completed)

- [x] Project structure created
- [x] Dependencies configured
- [x] Basic routing setup
- [x] Configuration management
- [x] Database connection pooling
- [x] Health check endpoint

### Phase 2: Core Endpoints (In Progress)

- [ ] Implement `/v1/api/search` endpoint
  - [ ] Query parser (verse reference parsing)
  - [ ] Book name utilities
  - [ ] Database queries for verse lookup
  - [ ] Keyword search implementation
  - [ ] Text processing utilities
  - [ ] Response formatting (JSON, text, HTML)

- [ ] Implement `/v1/api/like` endpoint
  - [ ] Database update query
  - [ ] Like count retrieval
  - [ ] Error handling

- [ ] Implement `/v1/api/wiki` endpoint
  - [ ] HTTP client setup
  - [ ] MediaWiki API integration
  - [ ] Response parsing

### Phase 3: Advanced Features

- [ ] Error handling middleware
- [ ] Request validation
- [ ] Logging middleware
- [ ] CORS configuration
- [ ] Rate limiting (if needed)

### Phase 4: Testing & Optimization

- [ ] Unit tests
- [ ] Integration tests
- [ ] Performance benchmarking
- [ ] Database query optimization

## Implementation Details

### Database Connection

The database connection uses `sqlx` with connection pooling:

```rust
let pool = MySqlPool::connect(database_url).await?;
```

This is similar to FastAPI's `aiomysql.create_pool()`.

### State Management

Axum uses `State` extractor to share application state:

```rust
#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: Settings,
}
```

This replaces FastAPI's dependency injection system.

### Error Handling

Rust's `Result` type provides compile-time error handling:

```rust
pub async fn handler() -> Result<Json<Response>, Error> {
    // ...
}
```

This is more explicit than FastAPI's exception-based error handling.

## Next Steps

1. **Implement Query Parser**: Port `app/utils/query_parser.py` to Rust
2. **Implement Book Utils**: Port `app/utils/book_utils.py` to Rust
3. **Implement Text Utils**: Port `app/utils/text_utils.py` to Rust
4. **Implement Wiki Utils**: Port `app/utils/wiki_utils.py` to Rust
5. **Complete Search Handler**: Implement full search logic
6. **Complete Like Handler**: Implement database update logic
7. **Complete Wiki Handler**: Implement MediaWiki API calls

## Performance Expectations

Based on benchmarks and typical Rust vs Python performance:

- **Response Time**: 2-10x faster
- **Memory Usage**: 50-70% less
- **Concurrency**: Better handling under high load
- **CPU Usage**: More efficient

## Testing the Setup

1. **Check Dependencies**:
   ```bash
   cargo check
   ```

2. **Build Project**:
   ```bash
   cargo build --release
   ```

3. **Run Server**:
   ```bash
   cargo run
   ```

4. **Test Endpoints**:
   ```bash
   curl http://localhost:8000/health
   curl http://localhost:8000/
   ```

## Environment Variables

Create a `.env` file based on `.env.example`:

```env
ENVIRONMENT=development
DATABASE_URL=mysql://user:password@localhost:3306/bible
SECRET_KEY=your_secret_key_here
WIKI_BASE_URL=https://bible.world
CORS_ORIGINS=*
API_TITLE=BibleEngine API
API_VERSION=1.0.0
LOG_LEVEL=INFO
```

## Resources

- [Axum Documentation](https://docs.rs/axum/)
- [sqlx Documentation](https://docs.rs/sqlx/)
- [Tokio Documentation](https://tokio.rs/)
- [Serde Documentation](https://serde.rs/)

## Conclusion

The Axum framework provides an excellent foundation for replacing FastAPI. The code structure is similar, the performance is significantly better, and Rust's type system provides additional safety guarantees.

The starter project is ready for implementation of the core business logic.
