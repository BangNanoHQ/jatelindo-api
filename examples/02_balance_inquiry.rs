/// Example: Check Account Balance
/// 
/// This example demonstrates how to check your account balance.
/// Note: You must login first to get a session token.
/// 
/// Usage:
///   cargo run --example 02_balance_inquiry

use jatelindo_api::{Credentials, JatelindoClient};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Balance Inquiry Example ===\n");

    // Load credentials from environment variables or .env file
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Logging in...");
    let token = client.login().await?;
    println!("✅ Login successful\n");

    // Step 2: Check Balance
    println!("Step 2: Checking account balance...\n");
    
    match client.balance_inquiry(&token).await {
        Ok(response) => {
            println!("✅ Balance inquiry successful!");
            
            if let Some(balance_data) = response.balance_data() {
                println!("\n📊 Account Information:");
                println!("  ┌─────────────────────────────────────────");
                println!("  │ Member: {}", balance_data.member.name);
                println!("  │ Username: {}", balance_data.member.username);
                println!("  ├─────────────────────────────────────────");
                println!("  │ Account: {}", balance_data.account.name.as_ref().unwrap_or(&"N/A".to_string()));
                println!("  │ Account ID: {}", balance_data.account.id.as_ref().unwrap_or(&"N/A".to_string()));
                println!("  ├─────────────────────────────────────────");
                println!("  │ 💰 Account Balance: {}", balance_data.account_balance);
                println!("  │ 🔒 Reserved Amount: {}", balance_data.reserved_amount);
                println!("  └─────────────────────────────────────────");
            }
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
        }
        Err(e) => {
            println!("❌ Balance inquiry failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Example completed ===");
    Ok(())
}
