# Jatelindo Transfer API - Rust Client Library

A Rust client library for the Jatelindo Transfer Service API, providing a type-safe and ergonomic interface for bank transfers and e-wallet transactions in Indonesia.

## Features

- ✅ **Type-safe API** - Strongly typed request/response models
- ✅ **Async/await support** - Built on tokio and ureq
- ✅ **Comprehensive error handling** - Detailed error types for all scenarios
- ✅ **Authentication management** - Automatic session token handling
- ✅ **Security** - Built-in MD5 and SHA256 hashing for API security
- ✅ **Header case sensitivity** - Handles exact `APIKey` header casing
- ✅ **All endpoints supported**:
  - Login / Session Management
  - Balance Inquiry
  - Transaction History
  - Account Inquiry (required before transfer)
  - Single Transfer
  - Transaction Status

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
jatelindo-api = "0.1.0"
tokio = { version = "1.32.0", features = ["full"] }
```

## Configuration

### Environment Variables

The library supports the following environment variables:

| Variable | Description | Default |
|----------|-------------|---------||
| `JATELINDO_ENV` | Environment: "development" or "production" | `development` |
| `JATELINDO_URL` | API Base URL | Auto-selected based on `JATELINDO_ENV` |
| `JATELINDO_TIMEOUT_SECONDS` | The longest a call may take. A transfer that timed out may have been sent: ask for its status | `55` |
| `JATELINDO_API_KEY` | Your API key | - |
| `JATELINDO_USERNAME` | Your username | - |
| `JATELINDO_PASSWORD` | Your password | - |
| `JATELINDO_SECRET` | Your secret key | - |

**Default URLs by Environment:**
- Development: `https://dev-transferonline.fello.id:14890`
- Production: `https://transferonline.fello.id:14890`

**Example `.env` file for development:**
```bash
JATELINDO_ENV=development
JATELINDO_URL=https://dev-transferonline.fello.id:14890
JATELINDO_API_KEY=534715a1-348e-11ee-80e3-00259064666c
JATELINDO_USERNAME=devids
JATELINDO_PASSWORD=dlijlk125
JATELINDO_SECRET=uihjbmn1281AS8sh1
```

**Example `.env` file for production:**
```bash
JATELINDO_ENV=production
JATELINDO_URL=https://transferonline.fello.id:14890
JATELINDO_API_KEY=your-production-api-key
JATELINDO_USERNAME=your-prod-username
JATELINDO_PASSWORD=your-prod-password
JATELINDO_SECRET=your-prod-secret
```

## Quick Start

```rust
use jatelindo_api::{Credentials, JatelindoClient, InquiryRequest, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create credentials from environment variables
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY")?,
        env::var("JATELINDO_USERNAME")?,
        env::var("JATELINDO_PASSWORD")?,
        env::var("JATELINDO_SECRET")?,
    );

    // Create client (reads JATELINDO_ENV and JATELINDO_URL from environment)
    // Defaults to development environment if JATELINDO_ENV is not set
    let client = JatelindoClient::new(credentials)?;

    // Login to get session token
    let token = client.login().await?;
    println!("Logged in successfully!");

    // Check balance
    let balance = client.balance_inquiry(&token).await?;
    println!("Balance: {:?}", balance.balance_data());

    // Inquiry before transfer (REQUIRED!)
    let inquiry_request = InquiryRequest::new(
        "1250010399080".to_string(),  // account number
        10000,                         // amount
        3,                             // channel ID (3 = Mandiri)
        "08123456789".to_string(),     // phone number
        "Lionel Messi".to_string(),    // name
    );

    let inquiry_response = client.inquiry(&token, inquiry_request).await?;
    println!("Account verified: {}", inquiry_response.inquiry_info.unwrap().account_name);

    // Execute transfer using exact name from inquiry
    let trace_number = format!("{}", chrono::Utc::now().timestamp()); // Numeric only!
    let transfer_request = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        inquiry_response.inquiry_info.unwrap().account_name,  // Use exact name from inquiry
    );

    let transfer_response = client.single_transfer(&token, transfer_request).await?;
    
    if transfer_response.needs_status_check() {
        println!("Transfer submitted, checking status...");
        // Check status after a delay
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        
        let status = client.transaction_status(
            &token,
            TransactionStatusRequest::new("TRACE123456789".to_string())
        ).await?;
        
        println!("Transaction status: {:?}", status.status_data());
    }

    Ok(())
}
```

## API Endpoints

### Login
Authenticate and obtain a session token:

```rust
let token = client.login().await?;
// Store this token and use it for subsequent requests
```

### Balance Inquiry
Check your account balance:

```rust
let balance = client.balance_inquiry(&token).await?;
if let Some(data) = balance.balance_data() {
    println!("Balance: {}", data.account_balance);
}
```

### Transaction History
Get transaction history for a date range:

```rust
use jatelindo_api::TransactionHistoryRequest;

let request = TransactionHistoryRequest::new(
    "2024-01-01".to_string(),
    "2024-01-31".to_string(),
);

let history = client.transaction_history(&token, request).await?;
for transaction in history.transactions() {
    println!("{}: {}", transaction.transaction_number, transaction.amount);
}
```

### Inquiry
Verify destination account before transfer:

```rust
let inquiry = InquiryRequest::new(
    "1234567890".to_string(),
    100000,
    4, // Channel ID
    "08123456789".to_string(),
    "John Doe".to_string(),
);

let response = client.inquiry(&token, inquiry).await?;
println!("Account: {}", response.inquiry_info.unwrap().account_name);
```

### Single Transfer
Execute a transfer:

```rust
let transfer = SingleTransferRequest::new(
    "1234567890".to_string(),
    "UNIQUE_TRACE_NUMBER".to_string(),
    100000,
    4,
    "08123456789".to_string(),
    "John Doe".to_string(),
);

let response = client.single_transfer(&token, transfer).await?;
```

### Transaction Status
Check the status of a transaction:

```rust
use jatelindo_api::TransactionStatusRequest;

let request = TransactionStatusRequest::new("TRACE_NUMBER".to_string());
let status = client.transaction_status(&token, request).await?;

if status.is_processed() {
    println!("Transaction completed!");
}
```

## Channel IDs

Common bank channel IDs:

- `1` - Fello
- `2` - Bank Permata
- `3` - Bank Mandiri
- `4` - Bank Central Asia (BCA)
- `5` - Bank BNI
- `6` - Bank BRI
- `901` - DANA (E-wallet)
- `902` - ShopeePay (E-wallet)
- `903` - GoPay (E-wallet)
- `904` - OVO (E-wallet)

See the [API documentation](docs/TRANSFER_API.md) for the complete list.

## Response Codes

The library provides a `ResponseCode` enum for handling API responses:

- `A00` - Transaction completed successfully
- `A01` - Transaction received (needs status check)
- `P16` - Duplicate transaction
- `T40` - Transaction failed
- `S14` - Invalid/Inactive account
- `E99` - Unknown error
- `E18` - Timeout

Check if a response needs status verification:

```rust
use jatelindo_api::ResponseCode;

let code = ResponseCode::from_code("A01");
if code.needs_status_check() {
    // Poll transaction status
}
```

## Error Handling

The library uses a comprehensive error type:

```rust
use jatelindo_api::{JatelindoError, Result};

match client.login().await {
    Ok(response) => println!("Success!"),
    Err(JatelindoError::ApiError { code, message, description }) => {
        eprintln!("API Error [{}]: {} - {}", code, message, description);
    }
    Err(JatelindoError::AuthenticationError(msg)) => {
        eprintln!("Auth error: {}", msg);
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

## Configuration

The client automatically reads configuration from environment variables:

```rust
// Set environment variables before creating the client
std::env::set_var("JATELINDO_ENV", "development");
std::env::set_var("JATELINDO_URL", "https://dev-transferonline.fello.id:14890");

let client = JatelindoClient::new(credentials)?;
```

### Switching Between Environments

Simply change your `.env` file:

**Development:**
```bash
JATELINDO_ENV=development
JATELINDO_URL=https://dev-transferonline.fello.id:14890
```

**Production:**
```bash
JATELINDO_ENV=production
JATELINDO_URL=https://transferonline.fello.id:14890
```

No code changes required!

## Security

The library handles all security requirements automatically:

- **MD5 hashing** of the secret key
- **SHA256 hashing** for RequestAuth headers
- **Base64 encoding** for Basic Authentication
- **Alphabetical parameter ordering** for hash generation

## Testing

Run the test suite:

```bash
cargo test
```

## Project Structure

```
src/
├── lib.rs              # Main library entry point
├── auth.rs             # Authentication and security
├── client.rs           # Main API client
├── config.rs           # Configuration management
├── error.rs            # Error types
├── types.rs            # Common types
└── transfer/           # Transfer API endpoints
    ├── mod.rs
    ├── login.rs
    ├── balance.rs
    ├── history.rs
    ├── inquiry.rs
    ├── single_transfer.rs
    └── status.rs
```

## License

This project is licensed under the MIT License.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Important Notes

### Transfer Workflow

⚠️ **CRITICAL**: You MUST perform an inquiry before executing a transfer, or you'll receive error T40 ("Transfer without inquiry").

**Correct workflow:**
```rust
// 1. Login
let token = client.login().await?;

// 2. Perform inquiry
let inquiry = InquiryRequest::new(/* ... */);
let inquiry_result = client.inquiry(&token, inquiry).await?;

// 3. Execute transfer using the EXACT name from inquiry
let transfer = SingleTransferRequest::new(
    account_no,
    trace_number,
    amount,
    channel_id,
    phone,
    inquiry_result.inquiry_info.unwrap().account_name,  // ← Use exact name!
);
client.single_transfer(&token, transfer).await?;
```

### Trace Number Requirements

Trace numbers must be:
- **Numeric only** (no letters or special characters)
- **Maximum 19 digits**
- **Unique** for each transaction

```rust
// ✅ Good
let trace_number = format!("{}", chrono::Utc::now().timestamp());

// ❌ Bad - contains letters
let trace_number = format!("TRACE{}", chrono::Utc::now().timestamp());
```

### Common Error Codes

| Code | Message | Solution |
|------|---------|----------|
| L21 | INVALID_SIGNATURE | Fixed in client - signature calculation is correct |
| T40 | Transfer without inquiry | Perform inquiry() before single_transfer() |
| T40 | Beneficiary name not same | Use exact name from inquiry result |
| P14 | Invalid trace number | Use numeric-only trace numbers (max 19 digits) |
| S14 | Invalid account | Account number doesn't exist |
| A14 | Invalid credential | Check API credentials |

### Test Accounts (Sandbox)

| Bank | Account Number | Name | Channel ID |
|------|----------------|------|------------|
| Mandiri | 1250010399080 | Lionel Messi | 3 |
| BCA | 7890654041 | Lionel Messi | 4 |
| BNI | 0449544599 | - | 5 |

## Documentation

- [Getting Started Guide](GETTING_STARTED.md) - Step-by-step tutorial
- [API Documentation](docs/TRANSFER_API.md) - Official API reference
- [Examples](examples/) - Working code examples
