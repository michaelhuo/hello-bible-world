# Rust Framework Recommendation for BibleEngine API

## Executive Summary

**Recommended Framework: Axum**

Axum is the best choice for replacing the Python FastAPI application with Rust. It provides:
- Modern async-first architecture (built on tokio)
- Excellent performance and scalability
- Type-safe request/response handling
- Clean, ergonomic API similar to FastAPI
- Strong ecosystem for database integration
- Built-in middleware support (CORS, logging, etc.)

## Framework Comparison

### 1. Axum ⭐ (Recommended)

**Pros:**
- ✅ Modern, async-first design (built on tokio)
- ✅ Excellent performance (comparable to Actix-web)
- ✅ Type-safe extractors and handlers
- ✅ Clean, ergonomic API similar to FastAPI
- ✅ Excellent middleware ecosystem (tower, tower-http)
- ✅ Built-in support for JSON, form data, query params
- ✅ Active development and strong community
- ✅ Works seamlessly with sqlx for database operations
- ✅ Excellent CORS support via tower-http

**Cons:**
- ⚠️ Relatively newer (but mature enough for production)
- ⚠️ Requires understanding of tokio async runtime

**Best For:** Modern async web APIs, high performance, type safety

### 2. Actix-web

**Pros:**
- ✅ Mature and battle-tested
- ✅ Excellent performance
- ✅ Rich middleware ecosystem
- ✅ Good documentation

**Cons:**
- ❌ More verbose than Axum
- ❌ Less ergonomic API
- ❌ Steeper learning curve

**Best For:** Maximum performance, mature ecosystem

### 3. Warp

**Pros:**
- ✅ Functional programming style
- ✅ Good performance
- ✅ Type-safe routing

**Cons:**
- ❌ Complex error handling
- ❌ Less intuitive for developers coming from FastAPI
- ❌ Smaller community

**Best For:** Functional programming enthusiasts

### 4. Rocket

**Pros:**
- ✅ Very easy to use
- ✅ Excellent developer experience
- ✅ Built-in features (JSON, forms, etc.)

**Cons:**
- ❌ Less async-focused
- ❌ Nightly Rust required (though stable support is improving)
- ❌ Lower performance compared to Axum/Actix

**Best For:** Rapid prototyping, developer experience

## Why Axum?

1. **Async-First Design**: Like FastAPI, Axum is built for async operations, making it perfect for I/O-bound operations like database queries and HTTP requests.

2. **Similar Ergonomics**: Axum's handler functions and extractors feel similar to FastAPI's dependency injection and route handlers.

3. **Database Integration**: Works excellently with `sqlx` for async MySQL/MariaDB operations with connection pooling.

4. **Type Safety**: Rust's type system + Axum's extractors provide compile-time guarantees similar to Pydantic models.

5. **Performance**: Axum consistently ranks among the fastest Rust web frameworks in benchmarks.

6. **Middleware**: Tower ecosystem provides excellent middleware (CORS, logging, compression, etc.) similar to FastAPI middleware.

## Technology Stack Recommendation

### Core Framework
- **Axum** (`axum`) - Web framework
- **Tokio** (`tokio`) - Async runtime (included with axum)

### Database
- **sqlx** (`sqlx`) - Async SQL toolkit with compile-time query checking
  - Supports MySQL/MariaDB
  - Connection pooling built-in
  - Type-safe queries

### Serialization
- **serde** (`serde`, `serde_json`) - JSON serialization/deserialization
  - Similar to Pydantic in Python
  - Type-safe request/response models

### Configuration
- **config** or **dotenv** - Environment variable management
  - Similar to pydantic-settings

### HTTP Client
- **reqwest** (`reqwest`) - For wiki API calls
  - Async HTTP client
  - Similar to httpx in Python

### Middleware
- **tower-http** - CORS, compression, logging middleware
- **tower** - Middleware framework

### Validation
- **validator** - Request validation (optional, Rust types provide most validation)

## Migration Strategy

### Phase 1: Basic Setup
1. Set up Axum project structure
2. Configure database connection pooling
3. Implement configuration management
4. Set up basic routing

### Phase 2: Core Endpoints
1. Implement `/health` endpoint
2. Implement `/v1/api/search` endpoint
3. Implement `/v1/api/like` endpoint
4. Implement `/v1/api/wiki` endpoint

### Phase 3: Advanced Features
1. Add request/response validation
2. Add error handling middleware
3. Add logging middleware
4. Add CORS middleware
5. Add rate limiting (if needed)

### Phase 4: Testing & Optimization
1. Add unit tests
2. Add integration tests
3. Performance benchmarking
4. Database query optimization

## Performance Expectations

Rust + Axum should provide:
- **2-10x faster** response times compared to Python FastAPI
- **Lower memory usage** (typically 50-70% less)
- **Better concurrency** handling under high load
- **Compile-time safety** catches errors before runtime

## Code Structure Comparison

### FastAPI (Python)
```python
@router.get("/search")
async def search_verses(q: str = Query(...)):
    results = await db.fetch_all(query)
    return SearchResponse(data=results)
```

### Axum (Rust)
```rust
async fn search_verses(
    Query(params): Query<SearchParams>,
    State(db): State<DatabasePool>,
) -> Json<SearchResponse> {
    let results = sqlx::query_as!(Verse, query)
        .fetch_all(&db)
        .await?;
    Json(SearchResponse { data: results })
}
```

## Conclusion

**Axum is the clear winner** for replacing FastAPI with Rust. It provides:
- Similar developer experience
- Better performance
- Type safety
- Excellent async support
- Strong ecosystem

The migration will result in a faster, more memory-efficient API while maintaining similar code structure and ergonomics.
