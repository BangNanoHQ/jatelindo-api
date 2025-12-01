/// UAT Negative Test Case 2.3: Transfer - Different Token
/// 
/// Test Case: Melakukan Transfer dengan token yang berbeda
/// Expected Result: Transfer fails with invalid/expired token error
/// Test: Use expired or invalid token for transfer
/// 
/// Usage:
///   cargo run --example uat/negative_transfer_2_3_different_token

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 2.3: Transfer - Different Token ===\n");
    println!("Test Case: Melakukan Transfer dengan token yang berbeda");
    println!("Expected: Transfer fails with invalid/expired token error\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    println!("Step 1: Login to get valid token...");
    let _valid_token = client.login().await?;
    println!("✅ Login successful\n");

    println!("Step 2: Using INVALID token for inquiry...");
    
    // Use a fake/invalid token
    let invalid_token = "INVALID_TOKEN_12345_THIS_SHOULD_FAIL";
    
    let inquiry = InquiryRequest::new(
        "1250010399080".to_string(),
        10000,
        3,
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&invalid_token, inquiry).await {
        Ok(_) => {
            println!("⚠️  Inquiry succeeded with invalid token (unexpected)\n");
        }
        Err(e) => {
            println!("✅ Inquiry failed with invalid token (expected): {}\n", e);
        }
    }

    println!("Step 3: Execute Transfer with INVALID token...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Test User".to_string(),
    )
    .with_description("UAT Negative Test 2.3 - Different Token".to_string());
    
    println!("  To Account: {}", transfer_request.account_no);
    println!("  Amount: IDR {}", transfer_request.amount);
    println!("  Token: {} (INVALID)", invalid_token);
    
    match client.single_transfer(&invalid_token, transfer_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            
            // Check for invalid token/authorization error
            match response.status.code() {
                ResponseCode::UnauthorizedAccess | ResponseCode::UnknownError => {
                    println!("\n✅ TEST PASSED: Invalid token properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: UnauthorizedAccess (A90) or UnknownError (E99)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Transfer failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Invalid token was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
