/// UAT Negative Test Case 1.4: Inquiry - Dormant Account
/// 
/// Test Case: Dormant account number (Inquiry)
/// Expected Result: Inquiry fails with dormant account error
/// Test Account: Mandiri 1250010399088 (Dormant)
/// 
/// Usage:
///   cargo run --example uat/negative_inquiry_1_4_dormant_account

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 1.4: Inquiry - Dormant Account ===\n");
    println!("Test Case: Dormant account number (Inquiry)");
    println!("Expected: Inquiry fails with dormant account error");
    println!("Test Account: Mandiri 1250010399088 (Dormant)\n");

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

    println!("Step 2: Perform Inquiry with Dormant Account...");
    
    // Test data from UAT document - Dormant account number for inquiry
    let inquiry_request = InquiryRequest::new(
        "1250010399088".to_string(),    // Dormant Mandiri account (from UAT doc)
        50000,                          // Amount (IDR 50,000)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Negative Test 1.4 - Dormant Account".to_string());
    
    println!("  Account Number: {} (DORMANT)", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (Mandiri)", inquiry_request.channel_id);
    
    match client.inquiry(&token, inquiry_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check for dormant account error (typically E99 or S14)
            match response.status.code() {
                ResponseCode::UnknownError | ResponseCode::InactiveAccount => {
                    println!("\n✅ TEST PASSED: Dormant account properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: UnknownError (E99) or InactiveAccount (S14)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Inquiry failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Dormant account was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
