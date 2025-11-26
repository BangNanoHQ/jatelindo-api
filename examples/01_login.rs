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
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Login Example ===\n");

    // Load credentials from environment variables or .env file
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    println!("Creating client for development environment...");
    let client = JatelindoClient::development(credentials)?;

    println!("Attempting login...\n");
    
    match client.login().await {
        Ok(token) => {
            println!("✅ Login successful!");
            
            println!("\nSession Token (first 50 chars):");
            println!("  {}", &token[..token.len().min(50)]);
            if token.len() > 50 {
                println!("  ... ({} more characters)", token.len() - 50);
            }
            
            println!("\n💡 Token Management:");
            println!("  - Token is valid for ~15 minutes");
            println!("  - Store it in your database, cache, or memory");
            println!("  - Pass it to other API methods as needed");
            println!("  - Example: client.balance_inquiry(&token).await");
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
