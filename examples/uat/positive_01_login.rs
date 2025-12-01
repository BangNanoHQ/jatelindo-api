/// UAT Positive Test Case 1: Login
/// 
/// Test Case: Verify successful login to Jatelindo Transfer API
/// Expected Result: Login successful and session token obtained
/// 
/// Usage:
///   cargo run --example uat/positive_01_login

use jatelindo_api::{Credentials, JatelindoClient};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 1: Login ===\n");
    println!("Test Case: Verify successful login");
    println!("Expected: Login successful with valid token\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    println!("Executing: Login request...");
    
    match client.login().await {
        Ok(token) => {
            println!("\n✅ TEST PASSED: Login successful!");
            println!("Token received (length: {} chars)", token.len());
            println!("Token preview: {}...", &token[..token.len().min(30)]);
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Login failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
