/// UAT Negative Test Case 1.2: Inquiry - Invalid Channel ID
/// 
/// Test Case: Memasukan data channelID tidak sesuai
/// Expected Result: Inquiry fails with invalid channel error
/// Test: Using invalid channel ID
/// 
/// Usage:
///   cargo run --example uat/negative_inquiry_1_2_invalid_channel

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 1.2: Inquiry - Invalid Channel ID ===\n");
    println!("Test Case: Memasukan data channelID tidak sesuai");
    println!("Expected: Inquiry fails with invalid channel error");
    println!("Test: Using invalid channel ID (999)\n");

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

    println!("Step 2: Perform Inquiry with Invalid Channel ID...");
    
    // Test with invalid channel ID
    let inquiry_request = InquiryRequest::new(
        "1250010399080".to_string(),    // Valid Mandiri account
        50000,                          // Amount (IDR 50,000)
        999,                            // Invalid Channel ID
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Negative Test 1.2 - Invalid Channel".to_string());
    
    println!("  Account Number: {}", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (INVALID)", inquiry_request.channel_id);
    
    match client.inquiry(&token, inquiry_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check if error is in response status using enum
            match response.status.code() {
                ResponseCode::InvalidDestination => {
                    println!("\n✅ TEST PASSED: Invalid channel ID properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Invalid channel ID was accepted");
                    println!("   Unexpected response: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Inquiry failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Invalid channel ID was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
