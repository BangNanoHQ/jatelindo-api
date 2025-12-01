# Response Codes

This document describes the `ResponseCode` enum and how to use it for type-safe handling of API responses.

## Overview

The Jatelindo Transfer API returns response codes as strings (e.g., "A00", "E18", "S14"). The `ResponseCode` enum provides a type-safe way to work with these codes, enabling pattern matching, compile-time checks, and better error handling.

## ResponseCode Enum

```rust
pub enum ResponseCode {
    /// A00 - PROCESSED: Transaction completed successfully
    Processed,
    /// A01 - REQUESTED: Transaction received (needs status check)
    Requested,
    /// P16 - DUPLICATE_TRANSACTION: Duplicate transaction entry
    DuplicateTransaction,
    /// T40 - TRANSACTION_FAILED: Transaction failed
    TransactionFailed,
    /// T40 - TRANSACTION_BLOCKED: Blocked by bank, too many requests
    TransactionBlocked,
    /// S14 - INACTIVE_ACCOUNT: Account is inactive
    InactiveAccount,
    /// S14 - INVALID_ACCOUNT: Account number not found
    InvalidAccount,
    /// T18 - TRANSACTION_AMOUNT_ABOVE_LIMIT: Amount exceeds maximum
    AmountAboveLimit,
    /// T16 - TRANSACTION_AMOUNT_BELOW_LIMIT: Amount below minimum
    AmountBelowLimit,
    /// T40 - TRANSACTION_REJECTED: Transaction rejected by destination bank
    TransactionRejected,
    /// D14 - INVALID_DESTINATION: Invalid channel ID
    InvalidDestination,
    /// E99 - UNKNOWN_ERROR: Unknown error (needs status check)
    UnknownError,
    /// E18 - TIMEOUT: Request timed out (needs status check)
    Timeout,
    /// A90 - UNAUTHORIZED_ACCESS: Authorization failed
    UnauthorizedAccess,
    /// S84 - NO_TRANSACTION: No transaction found
    NoTransaction,
    /// Other/unknown response code
    Other(String),
}
```

## Usage

### 1. Getting the ResponseCode from Status

```rust
let response = client.balance_inquiry(&token).await?;

// Get as enum
let code = response.status.code();

// Check the code
match code {
    ResponseCode::Processed => println!("Success!"),
    ResponseCode::Timeout => println!("Timed out, check status"),
    _ => println!("Other response"),
}
```

### 2. Using Helper Methods

```rust
// On ResponseCode
if code.is_success() {
    println!("Transaction successful");
}

if code.needs_status_check() {
    println!("Need to check transaction status");
}

// On Status directly
if response.status.is_success() {
    println!("Success!");
}

if response.status.is_error() {
    println!("Error occurred");
}
```

### 3. Pattern Matching

```rust
match response.status.code() {
    ResponseCode::Processed => {
        println!("✅ Transaction completed");
    }
    ResponseCode::Requested | ResponseCode::Timeout | ResponseCode::UnknownError => {
        println!("⏳ Need to check status");
        let status = client.transaction_status(&token, trace_number).await?;
    }
    ResponseCode::InvalidAccount | ResponseCode::InactiveAccount => {
        println!("❌ Account validation failed");
    }
    ResponseCode::DuplicateTransaction => {
        println!("⚠️  Duplicate transaction");
    }
    _ => {
        println!("Other response: {}", response.status.code());
    }
}
```

### 4. Converting Between String and Enum

```rust
// String to enum
let code = ResponseCode::from_code("A00");
assert_eq!(code, ResponseCode::Processed);

// Enum to string
let code_str = ResponseCode::Processed.to_code();
assert_eq!(code_str, "A00");

// Display (includes description)
println!("{}", ResponseCode::Processed);
// Output: "A00 - Transaction completed successfully"
```

### 5. Getting Descriptions

```rust
let code = ResponseCode::Timeout;
println!("{}", code.description());
// Output: "Request timed out"
```

## Response Code Categories

### Success Codes
- **A00 (Processed)**: Transaction completed successfully

### Pending Codes (Need Status Check)
- **A01 (Requested)**: Transaction received, being processed
- **E18 (Timeout)**: Request timed out
- **E99 (UnknownError)**: Unknown error occurred

### Error Codes
- **P16 (DuplicateTransaction)**: Duplicate trace number
- **T40 (TransactionFailed)**: Transaction failed
- **T40 (TransactionBlocked)**: Too many requests
- **T40 (TransactionRejected)**: Rejected by destination bank
- **S14 (InvalidAccount)**: Account not found
- **S14 (InactiveAccount)**: Account is inactive
- **T18 (AmountAboveLimit)**: Amount too high
- **T16 (AmountBelowLimit)**: Amount too low
- **D14 (InvalidDestination)**: Invalid channel ID
- **A90 (UnauthorizedAccess)**: Authorization failed
- **S84 (NoTransaction)**: Transaction not found

## Status Check Requirements

Some response codes indicate that you should check the transaction status later:

```rust
if response.status.needs_status_check() {
    // Wait a bit, then check status
    tokio::time::sleep(Duration::from_secs(5)).await;
    
    let status = client.transaction_status(&token, trace_number).await?;
    match status.status.code() {
        ResponseCode::Processed => println!("Transaction succeeded"),
        ResponseCode::TransactionFailed => println!("Transaction failed"),
        _ => println!("Still pending or other status"),
    }
}
```

## Complete Example

See `examples/response_code_usage.rs` for a complete working example:

```bash
cargo run --example response_code_usage
```

## Benefits of Using the Enum

1. **Type Safety**: Compile-time checking of response codes
2. **Pattern Matching**: Exhaustive matching ensures all cases are handled
3. **IDE Support**: Auto-completion and inline documentation
4. **Refactoring**: Easy to find all usages of specific response codes
5. **Maintainability**: Centralized response code definitions
6. **Readability**: Self-documenting code with meaningful variant names

## Migration from String-based Checks

### Before (String-based)
```rust
if response.status.response_code == "A00" {
    // Success
} else if response.status.response_code == "E18" || response.status.response_code == "E99" {
    // Need status check
}
```

### After (Enum-based)
```rust
match response.status.code() {
    ResponseCode::Processed => {
        // Success
    }
    ResponseCode::Timeout | ResponseCode::UnknownError => {
        // Need status check
    }
    _ => {
        // Other cases
    }
}
```

## See Also

- [Transfer API Documentation](TRANSFER_API.md)
- [UAT Test Results](../examples/uat/TEST_RESULTS.md)
- [Response Code Usage Example](../examples/response_code_usage.rs)
