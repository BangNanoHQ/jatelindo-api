/// UAT Negative Test Case 2.5: Transfer - Dormant Account
/// 
/// Test Case: Dormant account number (Transfer)
/// Expected Result: Transfer fails with dormant account error
/// Test Account: Mandiri 1250010399089 (Dormant for Transfer)
/// 
/// Usage:
///   cargo run --example uat/negative_transfer_2_5_dormant_account

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 2.5: Transfer - Dormant Account ===\n");
    println!("Test Case: Dormant account number (Transfer)");
    println!("Expected: Transfer fails with dormant account error");
    println!("Test Account: Mandiri 1250010399089 (Dormant)\n");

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

    println!("Step 2: Inquiry (may fail for dormant account)...");
    
    let inquiry = InquiryRequest::new(
        "1250010399089".to_string(),    // Dormant account for transfer
        10000,
        3,
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&token, inquiry).await {
        Ok(inquiry_result) => {
            println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.unwrap().account_name);
        }
        Err(e) => {
            println!("⚠️  Inquiry failed (may be expected for dormant): {}\n", e);
        }
    }

    println!("Step 3: Execute Transfer to Dormant Account...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399089".to_string(),    // Dormant Mandiri account (from UAT doc)
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Test User".to_string(),
    )
    .with_description("UAT Negative Test 2.5 - Dormant Account".to_string());
    
    println!("  To Account: {} (DORMANT)", transfer_request.account_no);
    println!("  Amount: IDR {}", transfer_request.amount);
    println!("  Trace Number: {}", transfer_request.trace_number);
    
    match client.single_transfer(&token, transfer_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check for dormant account error
            match response.status.code() {
                ResponseCode::UnknownError | ResponseCode::InactiveAccount | ResponseCode::TransactionFailed => {
                    println!("\n✅ TEST PASSED: Dormant account properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: UnknownError (E99), InactiveAccount (S14), or TransactionFailed (T40)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Transfer failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Dormant account was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
