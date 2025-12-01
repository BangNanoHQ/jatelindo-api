/// UAT Negative Test Case 1.3: Inquiry - Inactive Account
/// 
/// Test Case: Memasukkan accountNo inactive
/// Expected Result: Inquiry fails with inactive account error
/// Test Account: Mandiri 1250010399084 (Inactive)
/// 
/// Usage:
///   cargo run --example uat/negative_inquiry_1_3_inactive_account

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 1.3: Inquiry - Inactive Account ===\n");
    println!("Test Case: Memasukkan accountNo inactive");
    println!("Expected: Inquiry fails with inactive account error");
    println!("Test Account: Mandiri 1250010399084 (Inactive)\n");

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

    println!("Step 2: Perform Inquiry with Inactive Account...");
    
    // Test data from UAT document - Inactive account number
    let inquiry_request = InquiryRequest::new(
        "1250010399084".to_string(),    // Inactive Mandiri account (from UAT doc)
        50000,                          // Amount (IDR 50,000)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Negative Test 1.3 - Inactive Account".to_string());
    
    println!("  Account Number: {} (INACTIVE)", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (Mandiri)", inquiry_request.channel_id);
    
    match client.inquiry(&token, inquiry_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check for specific inactive account response code
            match response.status.code() {
                ResponseCode::InactiveAccount => {
                    println!("\n✅ TEST PASSED: Inactive account properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: InactiveAccount (S14)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Inquiry failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Inactive account was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
