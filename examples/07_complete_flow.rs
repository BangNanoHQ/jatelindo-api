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
    // Load .env file if it exists
    let _ = dotenvy::dotenv();
    
    println!("=== Jatelindo API - Complete Flow Example ===\n");

    // Load credentials from environment variables or .env file
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let mut client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Login");
    client.login().await?;
    println!("✅ Logged in\n");

    // Step 2: Check Balance
    println!("Step 2: Check Balance");
    let balance = client.balance_inquiry().await?;
    if let Some(data) = balance.balance_data() {
        println!("✅ Balance: {}\n", data.account_balance);
    }

    // Step 3: Inquiry
    println!("Step 3: Verify Destination Account");
    let inquiry = InquiryRequest::new(
        "1234567890".to_string(),
        50000,
        4,
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    let inquiry_result = client.inquiry(inquiry).await?;
    println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.account_name);

    println!("🛑 Transfer disabled for safety. See example 05 to enable.\n");

    println!("=== Flow completed ===");
    Ok(())
}
