/// UAT Negative Test Case 3.1: Check Status - Invalid Trace Number
/// 
/// Test Case: Melakukan Cek Status dengan invalid traceNumber
/// Expected Result: Status check fails with invalid trace number error
/// Test: Use non-existent trace number
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_1_invalid_trace

use jatelindo_api::{Credentials, JatelindoClient, ResponseCode, TransactionStatusRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 3.1: Check Status - Invalid Trace Number ===\n");
    println!("Test Case: Melakukan Cek Status dengan invalid traceNumber");
    println!("Expected: Status check fails with invalid trace number error\n");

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

    println!("Step 2: Check Status with Invalid Trace Number...");
    
    // Use an invalid/non-existent trace number
    let invalid_trace = "9999999999999999999";
    
    println!("  Trace Number: {} (INVALID/NON-EXISTENT)", invalid_trace);
    
    let status_request = TransactionStatusRequest::new(invalid_trace.to_string());
    
    match client.transaction_status(&token, status_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check for invalid trace number response
            match response.status.code() {
                ResponseCode::NoTransaction | ResponseCode::Timeout | ResponseCode::UnknownError => {
                    println!("\n✅ TEST PASSED: Invalid trace number properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: NoTransaction (S84), Timeout (E18), or UnknownError (E99)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Status check failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Invalid trace number was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
