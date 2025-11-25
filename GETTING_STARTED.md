# Getting Started with Jatelindo API Client

This guide will help you get started with the Jatelindo Transfer API Rust client.

## Table of Contents

- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Configuration](#configuration)
- [Quick Start](#quick-start)
- [API Workflow](#api-workflow)
- [Common Issues](#common-issues)
- [Examples](#examples)

## Prerequisites

- Rust 1.70 or higher
- Jatelindo API credentials (API Key, Username, Password, Secret)
- Access to Jatelindo development or production environment

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
jatelindo-api = { path = "." }
tokio = { version = "1.32.0", features = ["full"] }
dotenvy = "0.15"
```

## Configuration

### 1. Create Environment File

Create a `.env.dev` file in your project root:

```bash
JATELINDO_API_KEY=your_api_key_here
JATELINDO_USERNAME=your_username_here
JATELINDO_PASSWORD=your_password_here
JATELINDO_SECRET=your_secret_here
```

### 2. Load Environment Variables

```rust
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    Ok(())
}
```

## Quick Start

```rust
use jatelindo_api::{Credentials, JatelindoClient};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY")?,
        env::var("JATELINDO_USERNAME")?,
        env::var("JATELINDO_PASSWORD")?,
        env::var("JATELINDO_SECRET")?,
    );
    
    let mut client = JatelindoClient::development(credentials)?;
    client.login().await?;
    
    let balance = client.balance_inquiry().await?;
    if let Some(data) = balance.balance_data() {
        println!("Balance: {}", data.account_balance);
    }
    
    Ok(())
}
```

## API Workflow

### 1. Authentication

```rust
let mut client = JatelindoClient::development(credentials)?;
client.login().await?;
```

### 2. Check Balance

```rust
let balance = client.balance_inquiry().await?;
```

### 3. Account Inquiry (Required Before Transfer)

```rust
use jatelindo_api::InquiryRequest;

let inquiry = InquiryRequest::new(
    "1250010399080".to_string(),
    10000,
    3,
    "08123456789".to_string(),
    "Lionel Messi".to_string(),
);

let result = client.inquiry(inquiry).await?;
```

### 4. Execute Transfer

```rust
use jatelindo_api::SingleTransferRequest;

let trace_number = format!("{}", chrono::Utc::now().timestamp());

let transfer = SingleTransferRequest::new(
    "1250010399080".to_string(),
    trace_number,
    10000,
    3,
    "08123456789".to_string(),
    "Lionel Messi".to_string(),
);

let result = client.single_transfer(transfer).await?;
```

## Common Issues

### Transfer Without Inquiry (T40)

Always perform inquiry before transfer:

```rust
client.inquiry(inquiry).await?;
client.single_transfer(transfer).await?;
```

### Invalid Trace Number (P14)

Use numeric-only trace numbers:

```rust
let trace_number = format!("{}", chrono::Utc::now().timestamp());
```

### Name Mismatch (T40)

Use exact name from inquiry result.

## Examples

```bash
cargo run --example 00_validate_credentials
cargo run --example 01_login
cargo run --example 05_single_transfer
```
