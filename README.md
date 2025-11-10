# Jatelindo Transfer API - Rust Client Library

A Rust client library for the Jatelindo Transfer Service API, providing a type-safe and ergonomic interface for bank transfers and e-wallet transactions in Indonesia.

## Features

- ✅ **Type-safe API** - Strongly typed request/response models
- ✅ **Async/await support** - Built on tokio and reqwest
- ✅ **Comprehensive error handling** - Detailed error types for all scenarios
- ✅ **Authentication management** - Automatic session token handling
- ✅ **Security** - Built-in MD5 and SHA256 hashing for API security
- ✅ **All endpoints supported**:
  - Login / Session Management
  - Balance Inquiry
  - Transaction History
  - Account Inquiry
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
|----------|-------------|---------|
| `JATELINDO_DEV_URL` | Development API URL | `https://dev-transferonline.fello.id:14890` |
| `JATELINDO_PROD_URL` | Production API URL | `https://transferonline.fello.id:14890` |
| `JATELINDO_API_KEY` | Your API key | - |
| `JATELINDO_USERNAME` | Your username | - |
| `JATELINDO_PASSWORD` | Your password | - |
| `JATELINDO_SECRET` | Your secret key | - |

**Example `.env` file:**
```bash
JATELINDO_DEV_URL=https://dev-transferonline.fello.id:14890
JATELINDO_API_KEY=534715a1-348e-11ee-80e3-00259064666c
JATELINDO_USERNAME=devids
JATELINDO_PASSWORD=dlijlk125
JATELINDO_SECRET=uihjbmn1281AS8sh1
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

    // Create client for development environment
    // Uses JATELINDO_DEV_URL if set, otherwise uses default
    let mut client = JatelindoClient::development(credentials)?;

    // Login to get session token
    let login_response = client.login().await?;
    println!("Logged in successfully!");

    // Check balance
    let balance = client.balance_inquiry().await?;
    println!("Balance: {:?}", balance.balance_data());

    // Inquiry before transfer
    let inquiry_request = InquiryRequest::new(
        "1234567890".to_string(),  // account number
        100000,                     // amount
        4,                          // channel ID (BCA)
        "08123456789".to_string(),  // phone number
        "John Doe".to_string(),     // name
    )
    .with_description("Payment for invoice".to_string());

    let inquiry_response = client.inquiry(inquiry_request).await?;
    println!("Account name: {}", inquiry_response.inquiry_info.account_name);

    // Execute transfer
    let transfer_request = SingleTransferRequest::new(
        "1234567890".to_string(),
        "TRACE123456789".to_string(), // unique trace number
        100000,
        4,
        "08123456789".to_string(),
        "John Doe".to_string(),
    );

    let transfer_response = client.single_transfer(transfer_request).await?;
    
    if transfer_response.needs_status_check() {
        println!("Transfer submitted, checking status...");
        // Check status after a delay
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        
        let status = client.transaction_status(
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
let login_response = client.login().await?;
```

### Balance Inquiry
Check your account balance:

```rust
let balance = client.balance_inquiry().await?;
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

let history = client.transaction_history(request).await?;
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

let response = client.inquiry(inquiry).await?;
println!("Account: {}", response.inquiry_info.account_name);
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

let response = client.single_transfer(transfer).await?;
```

### Transaction Status
Check the status of a transaction:

```rust
use jatelindo_api::TransactionStatusRequest;

let request = TransactionStatusRequest::new("TRACE_NUMBER".to_string());
let status = client.transaction_status(request).await?;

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

### Development Environment

```rust
let client = JatelindoClient::development(credentials)?;
```

### Production Environment

```rust
let client = JatelindoClient::production(credentials)?;
```

### Custom Configuration

```rust
use jatelindo_api::Config;

let config = Config::new("https://custom-endpoint.com")?
    .with_timeout(60); // 60 seconds timeout

let client = JatelindoClient::new(config, credentials)?;
```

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

## Documentation

For detailed API documentation, see the [official API documentation](docs/TRANSFER_API.md).
