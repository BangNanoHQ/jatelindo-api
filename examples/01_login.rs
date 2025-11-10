/// Example: Login to Jatelindo Transfer API
/// 
/// This example demonstrates how to authenticate and obtain a session token.
/// 
/// Usage:
///   cargo run --example 01_login

use jatelindo_api::{Credentials, JatelindoClient};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Jatelindo API - Login Example ===\n");

    // Load credentials from environment variables
    // Set these before running:
    //   export JATELINDO_API_KEY="your_api_key"
    //   export JATELINDO_USERNAME="your_username"
    //   export JATELINDO_PASSWORD="your_password"
    //   export JATELINDO_SECRET="your_secret"
    
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    println!("Creating client for development environment...");
    let mut client = JatelindoClient::development(credentials)?;

    println!("Attempting login...\n");
    
    match client.login().await {
        Ok(response) => {
            println!("✅ Login successful!");
            
            if let Some(token) = response.token() {
                println!("\nSession Token (first 50 chars):");
                println!("  {}", &token[..token.len().min(50)]);
                if token.len() > 50 {
                    println!("  ... ({} more characters)", token.len() - 50);
                }
            }
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
            println!("  Description: {}", response.status.description);
            
            println!("\n✅ Token is now stored in the client and will be used for subsequent API calls");
        }
        Err(e) => {
            println!("❌ Login failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Example completed ===");
    Ok(())
}
