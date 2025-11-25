/// Example: Account Inquiry
/// 
/// This example demonstrates how to verify a destination account before transfer.
/// This is an important step to ensure the account exists and get the account holder's name.
/// 
/// Usage:
///   cargo run --example 04_inquiry

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Account Inquiry Example ===\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let mut client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Logging in...");
    client.login().await?;
    println!("✅ Login successful\n");

    // Step 2: Inquiry
    println!("Step 2: Performing account inquiry...\n");
    
    // Create inquiry request using valid test account from docs
    // Test account: Mandiri 1250010399080 (Lionel Messi)
    let inquiry_request = InquiryRequest::new(
        "1250010399080".to_string(),    // Valid Mandiri test account
        50000,                          // Amount (in IDR)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("Test inquiry".to_string())
    .with_email("test@example.com".to_string());
    
    println!("Inquiry Details:");
    println!("  Account Number: {}", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {}", inquiry_request.channel_id);
    println!("  Phone: {}", inquiry_request.phone_no);
    println!("  Name: {}", inquiry_request.name);
    if let Some(desc) = &inquiry_request.description {
        println!("  Description: {}", desc);
    }
    if let Some(email) = &inquiry_request.email {
        println!("  Email: {}", email);
    }
    println!();
    
    match client.inquiry(inquiry_request).await {
        Ok(response) => {
            println!("✅ Inquiry successful!");
            
            println!("\n🏦 Account Information:");
            println!("  ┌─────────────────────────────────────────");
            println!("  │ Account Holder: {}", response.inquiry_info.account_name);
            println!("  │ Account Number: {}", response.inquiry_info.account_no);
            println!("  │ Bank: {}", response.inquiry_info.bank_name);
            if let Some(admin) = &response.inquiry_info.customer_admin {
                println!("  │ Admin Fee: IDR {}", admin);
            }
            println!("  └─────────────────────────────────────────");
            
            println!("\n📝 Reference ID: {}", response.reference_id);
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
            println!("  Description: {}", response.status.description);
            
            println!("\n💡 Tip: Save the reference ID if you need to track this inquiry");
        }
        Err(e) => {
            println!("❌ Inquiry failed!");
            println!("Error: {}", e);
            println!("\n💡 Common reasons for failure:");
            println!("  - Invalid account number");
            println!("  - Inactive account");
            println!("  - Invalid channel ID");
            println!("  - Network issues");
            return Err(e.into());
        }
    }

    println!("\n=== Example completed ===");
    Ok(())
}
