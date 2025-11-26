# Stateless Client Migration Guide

The `jatelindo-api` client has been refactored to be fully stateless. This allows you to manage session tokens however you want (Postgres, Redis, memory, etc.).

## What Changed

### Before (Stateful)
```rust
let mut client = JatelindoClient::development(credentials)?;

// Login stores token in client
client.login().await?;

// Methods use stored token
let balance = client.balance_inquiry().await?;
let inquiry = client.inquiry(request).await?;
let transfer = client.single_transfer(request).await?;
```

### After (Stateless)
```rust
let client = JatelindoClient::development(credentials)?;

// Login returns token string (NOT stored)
let token = client.login().await?;

// Store token however you want
save_token_to_db(&token).await?;

// Pass token to each method
let balance = client.balance_inquiry(&token).await?;
let inquiry = client.inquiry(&token, request).await?;
let transfer = client.single_transfer(&token, request).await?;
```

## API Changes

| Method | Old Signature | New Signature |
|--------|--------------|---------------|
| `login()` | `async fn login(&mut self) -> Result<LoginResponse>` | `async fn login(&self) -> Result<String>` |
| `balance_inquiry()` | `async fn balance_inquiry(&self) -> Result<...>` | `async fn balance_inquiry(&self, token: &str) -> Result<...>` |
| `transaction_history()` | `async fn transaction_history(&self, req) -> Result<...>` | `async fn transaction_history(&self, token: &str, req) -> Result<...>` |
| `inquiry()` | `async fn inquiry(&self, req) -> Result<...>` | `async fn inquiry(&self, token: &str, req) -> Result<...>` |
| `single_transfer()` | `async fn single_transfer(&self, req) -> Result<...>` | `async fn single_transfer(&self, token: &str, req) -> Result<...>` |
| `transaction_status()` | `async fn transaction_status(&self, req) -> Result<...>` | `async fn transaction_status(&self, token: &str, req) -> Result<...>` |

## Removed Methods

- `session_token()` - No longer needed
- `set_session_token()` - No longer needed

## Benefits

### 1. **Horizontal Scalability**
```rust
// Multiple pods can share the same token from Postgres
let token = db.get_jatelindo_token().await?;
let client = JatelindoClient::development(credentials)?;
let balance = client.balance_inquiry(&token).await?;
```

### 2. **Concurrent Requests**
```rust
let token = get_token().await?;

// All use the same token - safe and efficient!
tokio::join!(
    client.balance_inquiry(&token),
    client.inquiry(&token, req1),
    client.inquiry(&token, req2),
);
```

### 3. **Flexible Token Management**
```rust
// Store in Postgres
sqlx::query("INSERT INTO tokens (service, token, expires_at) VALUES ($1, $2, $3)")
    .bind("jatelindo")
    .bind(&token)
    .bind(Utc::now() + Duration::minutes(14))
    .execute(&pool)
    .await?;

// Or Redis
redis.set_ex("jatelindo:token", &token, 840).await?;

// Or in-memory cache
cache.insert("jatelindo_token", token, Duration::from_secs(840));
```

### 4. **No Mutable Client**
```rust
// Client can be immutable and shared
let client = Arc::new(JatelindoClient::development(credentials)?);

// Clone is cheap, no state to worry about
let client_clone = client.clone();
tokio::spawn(async move {
    let token = get_token().await?;
    client_clone.balance_inquiry(&token).await
});
```

## Example: Wrapper Service with Postgres

```rust
use sqlx::PgPool;
use jatelindo_api::{Credentials, JatelindoClient};

pub struct JatelindoService {
    client: JatelindoClient,
    db: PgPool,
}

impl JatelindoService {
    pub fn new(credentials: Credentials, db: PgPool) -> Result<Self> {
        Ok(Self {
            client: JatelindoClient::development(credentials)?,
            db,
        })
    }
    
    /// Get a valid token (from DB or login if expired)
    async fn get_token(&self) -> Result<String> {
        // Try to get from DB
        let row = sqlx::query!(
            "SELECT token, expires_at FROM jatelindo_tokens 
             WHERE service = 'main' AND expires_at > NOW()"
        )
        .fetch_optional(&self.db)
        .await?;
        
        if let Some(row) = row {
            return Ok(row.token);
        }
        
        // Token expired or missing - login
        let token = self.client.login().await?;
        
        // Store in DB
        sqlx::query!(
            "INSERT INTO jatelindo_tokens (service, token, expires_at)
             VALUES ('main', $1, NOW() + INTERVAL '14 minutes')
             ON CONFLICT (service) DO UPDATE
             SET token = $1, expires_at = NOW() + INTERVAL '14 minutes'",
            &token
        )
        .execute(&self.db)
        .await?;
        
        Ok(token)
    }
    
    /// Execute transfer (stateless)
    pub async fn transfer(&self, req: TransferRequest) -> Result<TransferResponse> {
        let token = self.get_token().await?;
        
        // Inquiry first
        let inquiry = self.client.inquiry(&token, req.to_inquiry()).await?;
        
        // Then transfer
        let transfer = self.client.single_transfer(&token, req.to_transfer(&inquiry)).await?;
        
        Ok(transfer)
    }
}
```

## Migration Checklist

- [ ] Update all `client.login()` calls to store the returned token
- [ ] Add `token` parameter to all API method calls
- [ ] Remove `mut` from client declarations (no longer needed)
- [ ] Implement token storage (Postgres, Redis, or memory)
- [ ] Add token refresh logic
- [ ] Update error handling for expired tokens
- [ ] Test concurrent requests with same token

## Token Lifetime

- Tokens are valid for approximately **15 minutes**
- Store with a **14-minute TTL** to be safe
- Implement automatic refresh before expiration
- Handle `A14` (INVALID_CREDENTIAL) errors by refreshing token
