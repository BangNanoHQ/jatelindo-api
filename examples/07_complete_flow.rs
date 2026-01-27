/// Example: Complete Transfer Flow
/// 
/// This demonstrates a complete transfer flow:
/// 1. Login
/// 2. Check balance
/// 3. Inquiry destination account
/// 4. Execute transfer
/// 5. Check transaction status
/// 
/// Usage:
///   cargo run --example 07_complete_flow

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, SingleTransferRequest, TransactionStatusRequest};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Complete Flow Example ===\n");

    // Load credentials from environment variables or .env file
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Login");
    let token = client.login().await?;
    println!("✅ Logged in\n");

    // Step 2: Check Balance (may fail with test credentials)
    println!("Step 2: Check Balance");
    match client.balance_inquiry(&token).await {
        Ok(balance) => {
            if let Some(data) = balance.balance_data() {
                println!("✅ Balance: {}\n", data.account_balance);
            }
        }
        Err(e) => {
            println!("⚠️  Balance inquiry not available (this is normal for test credentials)");
            println!("   Error: {}\n", e);
        }
    }

    // Step 3: Inquiry (using test account from docs)
    println!("Step 3: Verify Destination Account");
    let inquiry = InquiryRequest::new(
        "1250010399080".to_string(), // Valid Mandiri test account
        50000,
        3, // Channel 3 = Mandiri (from Postman collection)
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&token, inquiry).await {
        Ok(inquiry_result) => {
            println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.unwrap().account_name);
        }
        Err(e) => {
            println!("⚠️  Inquiry failed (this may be normal for test accounts)");
            println!("   Error: {}\n", e);
        }
    }

    println!("🛑 Transfer disabled for safety. See example 05 to enable.\n");

    println!("=== Flow completed ===");
    Ok(())
}
