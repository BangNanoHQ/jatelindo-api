# Development Guide

## Project Structure

```
jatelindo-api/
├── Cargo.toml              # Dependencies and package metadata
├── README.md               # User-facing documentation
├── DEVELOPMENT.md          # This file
├── docs/
│   └── TRANSFER_API.md     # Official API documentation
├── examples/
│   └── basic_usage.rs      # Example usage
└── src/
    ├── lib.rs              # Library entry point
    ├── auth.rs             # Authentication & security (MD5, SHA256, Base64)
    ├── client.rs           # Main API client with all endpoint methods
    ├── config.rs           # Configuration and endpoint URLs
    ├── error.rs            # Error types and Result alias
    ├── types.rs            # Common types (Status, ResponseCode, etc.)
    └── transfer/           # Transfer API endpoint modules
        ├── mod.rs          # Module exports
        ├── login.rs        # Login endpoint
        ├── balance.rs      # Balance inquiry endpoint
        ├── history.rs      # Transaction history endpoint
        ├── inquiry.rs      # Account inquiry endpoint
        ├── single_transfer.rs  # Single transfer endpoint
        └── status.rs       # Transaction status endpoint
```

## Building and Testing

### Check compilation
```bash
cargo check
```

### Run tests
```bash
cargo test
```

### Run tests with output
```bash
cargo test -- --nocapture
```

### Run specific test
```bash
cargo test test_basic_auth
```

### Build documentation
```bash
cargo doc --open
```

### Run example
```bash
cargo run --example basic_usage
```

## Adding New Endpoints

To add a new endpoint:

1. **Create endpoint module** in `src/transfer/`:
   ```rust
   // src/transfer/new_endpoint.rs
   use crate::types::Status;
   use serde::{Deserialize, Serialize};

   #[derive(Debug, Clone, Serialize, Deserialize)]
   pub struct NewEndpointRequest {
       // fields
   }

   #[derive(Debug, Clone, Serialize, Deserialize)]
   pub struct NewEndpointResponse {
       pub status: Status,
       // other fields
   }
   ```

2. **Export in transfer/mod.rs**:
   ```rust
   pub mod new_endpoint;
   pub use new_endpoint::{NewEndpointRequest, NewEndpointResponse};
   ```

3. **Add endpoint constant** in `src/config.rs`:
   ```rust
   pub const NEW_ENDPOINT: &str = "/Api/Host/Transfer/NewEndpoint";
   ```

4. **Add client method** in `src/client.rs`:
   ```rust
   pub async fn new_endpoint(&self, request: NewEndpointRequest) -> Result<NewEndpointResponse> {
       let token = self.ensure_authenticated()?;
       let url = self.config.endpoint(endpoints::NEW_ENDPOINT)?;
       
       // Build params for RequestAuth if needed
       let mut params = BTreeMap::new();
       // ... add params
       let request_auth = self.generate_request_auth(&params)?;
       
       let response = self.http_client
           .post(url)
           .header("APIKey", &self.credentials.api_key)
           .header("RequestAuth", request_auth)
           .header("Authorization", token.bearer_token())
           .form(&request)
           .send()
           .await?;
           
       let result: NewEndpointResponse = response.json().await?;
       
       if !result.is_success() {
           return Err(JatelindoError::ApiError {
               code: result.status.response_code.clone(),
               message: result.status.message.clone(),
               description: result.status.description.clone(),
           });
       }
       
       Ok(result)
   }
   ```

5. **Add tests** in the endpoint module

6. **Update lib.rs exports** if needed

## Security Implementation

### MD5 Hashing (Secret)
The secret key is hashed using MD5:
```rust
let digest = md5::compute(secret.as_bytes());
format!("{:x}", digest)
```

### SHA256 Hashing (RequestAuth)
Request authentication uses SHA256 with alphabetically sorted parameters:
```rust
// Format: secret=HASHED_SECRET/param1=value1/param2=value2
let mut hasher = Sha256::new();
hasher.update(auth_string.as_bytes());
format!("{:x}", hasher.finalize())
```

### Base64 Encoding (BasicAuth)
Username and password are base64 encoded:
```rust
let auth_string = format!("{}:{}", username, password);
general_purpose::STANDARD.encode(auth_string.as_bytes())
```

## API Flow

### Typical Usage Flow
1. **Create credentials** with API key, username, password, and secret
2. **Create client** (development or production)
3. **Login** to get session token (automatically stored in client)
4. **Make API calls** - token is automatically included
5. **Handle responses** - check status codes and handle errors

### RequestAuth Parameter Order
Parameters MUST be in alphabetical order for hash generation:
- ✅ `accountNo`, `amount`, `channelID`, `description`, `name`, `phoneNo`, `token`
- ❌ `name`, `accountNo`, `amount` (wrong order)

## Response Codes

### Success Codes
- `A00` - PROCESSED - Transaction completed
- `A01` - REQUESTED - Transaction received (check status later)

### Error Codes
- `P16` - DUPLICATE_TRANSACTION
- `T40` - TRANSACTION_FAILED
- `T18` - TRANSACTION_AMOUNT_ABOVE_LIMIT
- `T16` - TRANSACTION_AMOUNT_BELOW_LIMIT
- `S14` - INACTIVE_ACCOUNT / INVALID_ACCOUNT
- `E99` - UNKNOWN_ERROR (needs status check)
- `E18` - TIMEOUT (needs status check)
- `A90` - UNAUTHORIZED_ACCESS
- `S84` - NO_TRANSACTION

## Testing Strategy

### Unit Tests
Each module has its own tests:
- `auth.rs` - Test MD5, SHA256, Base64 encoding
- `config.rs` - Test URL building
- `transfer/*` - Test request/response serialization

### Integration Tests
Create integration tests in `tests/` directory for end-to-end flows.

### Example Test
```rust
#[test]
fn test_request_serialization() {
    let request = InquiryRequest::new(
        "1234567890".to_string(),
        100000,
        4,
        "08123456789".to_string(),
        "John Doe".to_string(),
    );
    
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("accountNo"));
}
```

## Common Development Tasks

### Update dependencies
```bash
cargo update
```

### Format code
```bash
cargo fmt
```

### Run clippy (linter)
```bash
cargo clippy
```

### Check for unused dependencies
```bash
cargo machete  # Install with: cargo install cargo-machete
```

## Debugging Tips

### Enable request logging
Add to your code:
```rust
env_logger::init();
```

And run with:
```bash
RUST_LOG=debug cargo run --example basic_usage
```

### Print request/response
```rust
println!("Request: {:#?}", request);
println!("Response: {:#?}", response);
```

### Test with mock data
Use the test JSON examples from the official API documentation.

## Next Steps for Implementation

After the skeleton is complete, you should:

1. **Test with real credentials** - Verify all endpoints work
2. **Add retry logic** - Handle transient failures
3. **Add rate limiting** - Respect API limits
4. **Add logging** - Use `tracing` or `log` crate
5. **Add timeout handling** - Per-request timeouts
6. **Add webhook support** - If API supports callbacks
7. **Add batch operations** - If API supports bulk transfers
8. **Add connection pooling** - Reuse HTTP connections
9. **Add metrics** - Track API usage and performance
10. **Add comprehensive error recovery** - Handle edge cases

## Performance Considerations

- HTTP client is reused across requests
- Session token is cached until expiration
- Use connection pooling (already enabled in reqwest)
- Consider implementing request batching if supported

## Security Best Practices

- Never hardcode credentials
- Use environment variables or secure vaults
- Rotate API keys regularly
- Log security events
- Validate all responses
- Use HTTPS only (enforced in config)
