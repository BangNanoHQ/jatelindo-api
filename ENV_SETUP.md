# Environment Variables Setup Guide

## Overview

The Jatelindo API client supports configuration via environment variables, following the same pattern as `iak-api`.

## Supported Environment Variables

| Variable | Description | Required | Default |
|----------|-------------|----------|---------|
| `JATELINDO_DEV_URL` | Development API endpoint | No | `https://dev-transferonline.fello.id:14890` |
| `JATELINDO_PROD_URL` | Production API endpoint | No | `https://transferonline.fello.id:14890` |
| `JATELINDO_API_KEY` | Your API key | Yes | - |
| `JATELINDO_USERNAME` | Your username | Yes | - |
| `JATELINDO_PASSWORD` | Your password | Yes | - |
| `JATELINDO_SECRET` | Your secret key | Yes | - |

## Setup Methods

### Method 1: Using .env File (Recommended for Development)

1. **Copy the example file:**
   ```bash
   cp .env.example .env
   ```

2. **Edit `.env` with your credentials:**
   ```bash
   # .env
   JATELINDO_API_KEY=534715a1-348e-11ee-80e3-00259064666c
   JATELINDO_USERNAME=devids
   JATELINDO_PASSWORD=dlijlk125
   JATELINDO_SECRET=uihjbmn1281AS8sh1
   
   # Optional: Override default URLs
   # JATELINDO_DEV_URL=https://10.254.254.12:14890
   ```

3. **Run examples (they automatically load .env):**
   ```bash
   cargo run --example 00_validate_credentials
   ```

### Method 2: Export Environment Variables

```bash
export JATELINDO_API_KEY="534715a1-348e-11ee-80e3-00259064666c"
export JATELINDO_USERNAME="devids"
export JATELINDO_PASSWORD="dlijlk125"
export JATELINDO_SECRET="uihjbmn1281AS8sh1"

# Optional: Use private IP
export JATELINDO_DEV_URL="https://10.254.254.12:14890"

cargo run --example 00_validate_credentials
```

### Method 3: Inline (One-time use)

```bash
JATELINDO_API_KEY="..." JATELINDO_USERNAME="..." cargo run --example 00_validate_credentials
```

### Method 4: Using direnv (Recommended for Teams)

1. **Install direnv:**
   ```bash
   # macOS
   brew install direnv
   
   # Add to your shell config (~/.zshrc or ~/.bashrc)
   eval "$(direnv hook zsh)"
   ```

2. **Create `.envrc` file:**
   ```bash
   # .envrc
   export JATELINDO_API_KEY="534715a1-348e-11ee-80e3-00259064666c"
   export JATELINDO_USERNAME="devids"
   export JATELINDO_PASSWORD="dlijlk125"
   export JATELINDO_SECRET="uihjbmn1281AS8sh1"
   ```

3. **Allow direnv:**
   ```bash
   direnv allow
   ```

Now environment variables are automatically loaded when you `cd` into the project!

## Usage in Code

### Using Environment Variables

```rust
use jatelindo_api::{Credentials, JatelindoClient};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file (only needed in examples, not in library code)
    let _ = dotenvy::dotenv();
    
    // Read from environment variables
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY")?,
        env::var("JATELINDO_USERNAME")?,
        env::var("JATELINDO_PASSWORD")?,
        env::var("JATELINDO_SECRET")?,
    );
    
    // Client automatically uses JATELINDO_DEV_URL if set
    let mut client = JatelindoClient::development(credentials)?;
    
    // ... use client
    Ok(())
}
```

### Using Custom URL

```rust
use jatelindo_api::{Config, Credentials, JatelindoClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let credentials = Credentials::new(/* ... */);
    
    // Option 1: Use environment variable
    let config = Config::development()?;  // Uses JATELINDO_DEV_URL if set
    
    // Option 2: Hardcode URL
    let config = Config::new("https://10.254.254.12:14890")?;
    
    let mut client = JatelindoClient::new(config, credentials)?;
    Ok(())
}
```

## Private IP vs Public IP

The Jatelindo API has two endpoints:

### Public Endpoint (Default)
```
https://dev-transferonline.fello.id:14890
```
- Requires IP whitelisting
- Accessible from internet
- Use this if you're connecting from outside Jatelindo's network

### Private Endpoint
```
https://10.254.254.12:14890
```
- Only accessible from within Jatelindo's network
- No IP whitelisting needed (if you're on their network)
- Use this if you're on Jatelindo's VPN or internal network

**To use private IP:**
```bash
export JATELINDO_DEV_URL="https://10.254.254.12:14890"
```

## Security Best Practices

### ✅ DO:
- Use `.env` files for local development
- Add `.env` to `.gitignore` (already done)
- Use environment variables in CI/CD
- Rotate credentials regularly
- Use different credentials for dev/staging/prod

### ❌ DON'T:
- Commit `.env` files to git
- Hardcode credentials in source code
- Share credentials in chat/email
- Use production credentials in development
- Commit `.env.example` with real credentials

## Troubleshooting

### "Connection refused" Error
**Cause:** Your IP is not whitelisted or you're using the wrong endpoint.

**Solutions:**
1. Contact Jatelindo to whitelist your IP
2. Try the private IP if you're on their network:
   ```bash
   export JATELINDO_DEV_URL="https://10.254.254.12:14890"
   ```

### "Environment variable not found" Error
**Cause:** Required environment variables are not set.

**Solution:**
```bash
# Check if variables are set
env | grep JATELINDO

# Set missing variables
export JATELINDO_API_KEY="your_key_here"
```

### .env File Not Loading
**Cause:** The `.env` file is not in the project root or `dotenvy::dotenv()` is not called.

**Solution:**
1. Ensure `.env` is in `/Users/paramaw/workspace/rust_proj/jatelindo-api/.env`
2. Examples automatically load `.env`, but your own code needs:
   ```rust
   let _ = dotenvy::dotenv();
   ```

## Examples

All examples support environment variables:

```bash
# Test with default credentials (from .env or hardcoded)
cargo run --example 00_validate_credentials

# Test with custom URL
JATELINDO_DEV_URL="https://10.254.254.12:14890" cargo run --example 00_validate_credentials

# Test login only
cargo run --example 01_login

# Test balance inquiry
cargo run --example 02_balance_inquiry
```

## Comparison with iak-api

Both libraries follow the same pattern:

| Feature | iak-api | jatelindo-api |
|---------|---------|---------------|
| Environment variables | ✅ Yes | ✅ Yes |
| .env file support | ❌ Manual | ✅ Automatic (in examples) |
| Variable prefix | `IAK_API_` | `JATELINDO_` |
| URL configuration | `IAK_API_ENV=PROD/DEV` | `JATELINDO_DEV_URL` / `JATELINDO_PROD_URL` |
| Fallback defaults | ❌ Panics if not set | ✅ Uses sensible defaults |

## Next Steps

1. ✅ Copy `.env.example` to `.env`
2. ✅ Fill in your credentials
3. ✅ Run validation: `cargo run --example 00_validate_credentials`
4. ✅ If connection fails, try private IP or contact Jatelindo for IP whitelisting
