/// UAT Positive Test Case 2: Balance Inquiry
/// 
/// Test Case: Verify successful balance inquiry
/// Expected Result: Account balance retrieved successfully
/// 
/// Usage:
///   cargo run --example uat/positive_02_balance_inquiry

use jatelindo_api::{Credentials, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 2: Balance Inquiry ===\n");
    println!("Test Case: Verify successful balance inquiry");
    println!("Expected: Account balance retrieved successfully\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    println!("Step 1: Login...");
    let token = client.login().await?;
    println!("✅ Login successful\n");

    println!("Step 2: Balance Inquiry...");
    
    match client.balance_inquiry(&token).await {
        Ok(response) => {
            println!("\n✅ TEST PASSED: Balance inquiry successful!");
            
            if let Some(balance_data) = response.balance_data() {
                println!("\nAccount Details:");
                println!("  Member: {}", balance_data.member.name);
                println!("  Username: {}", balance_data.member.username);
                println!("  Account Balance: {}", balance_data.account_balance);
                println!("  Reserved Amount: {}", balance_data.reserved_amount);
            }
            
            println!("\nResponse Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Balance inquiry failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
