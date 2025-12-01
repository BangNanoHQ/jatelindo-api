/// UAT Negative Test Case 1.1: Inquiry - Invalid Account Number
/// 
/// Test Case: Memasukan data accountNo tidak sesuai
/// Expected Result: Inquiry fails with invalid account error
/// Test Account: Mandiri 1250010399081 (Invalid)
/// 
/// Usage:
///   cargo run --example uat/negative_inquiry_1_1_invalid_account

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 1.1: Inquiry - Invalid Account Number ===\n");
    println!("Test Case: Memasukan data accountNo tidak sesuai");
    println!("Expected: Inquiry fails with invalid account error");
    println!("Test Account: Mandiri 1250010399081 (Invalid)\n");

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

    println!("Step 2: Perform Inquiry with Invalid Account...");
    
    // Test data from UAT document - Invalid account number
    let inquiry_request = InquiryRequest::new(
        "1250010399081".to_string(),    // Invalid Mandiri account (from UAT doc)
        50000,                          // Amount (IDR 50,000)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Negative Test 1.1 - Invalid Account".to_string());
    
    println!("  Account Number: {} (INVALID)", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (Mandiri)", inquiry_request.channel_id);
    
    match client.inquiry(&token, inquiry_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check if error is in response status using enum
            match response.status.code() {
                ResponseCode::InvalidAccount | ResponseCode::InactiveAccount => {
                    println!("\n✅ TEST PASSED: Invalid account properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Invalid account was accepted");
                    println!("   Unexpected response: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Inquiry failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Invalid account number was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
