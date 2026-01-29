/// UAT Positive Test Case 4: Inquiry
/// 
/// Test Case: Verify successful account inquiry
/// Expected Result: Account information retrieved successfully
/// Test Account: Mandiri 1250010399080
/// 
/// Usage:
///   cargo run --example uat/positive_04_inquiry

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 4: Inquiry ===\n");
    println!("Test Case: Verify successful account inquiry");
    println!("Expected: Account information retrieved successfully");
    println!("Test Account: Mandiri 1250010399080\n");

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

    println!("Step 2: Perform Account Inquiry...");
    
    // Test data from UAT document
    let inquiry_request = InquiryRequest::new(
        "1250010399080".to_string(),    // Valid Mandiri test account
        50000,                          // Amount (IDR 50,000)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Positive Test - Inquiry".to_string())
    .with_email("uat@test.com".to_string());
    
    println!("  Account Number: {}", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (Mandiri)", inquiry_request.channel_id);
    
    match client.inquiry(&token, inquiry_request).await {
        Ok(response) => {
            println!("\n✅ TEST PASSED: Inquiry successful!");
            
            println!("\nAccount Information:");
            println!("  Account Holder: {}", response.inquiry_info.as_ref().unwrap().account_name);
            println!("  Account Number: {}", response.inquiry_info.as_ref().unwrap().account_no);
            println!("  Bank: {}", response.inquiry_info.as_ref().unwrap().bank_name);
            if let Some(admin) = &response.inquiry_info.as_ref().unwrap().customer_admin {
                println!("  Admin Fee: IDR {}", admin);
            }
            
            println!("\nReference ID: {}", response.reference_id.unwrap());
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Inquiry failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
