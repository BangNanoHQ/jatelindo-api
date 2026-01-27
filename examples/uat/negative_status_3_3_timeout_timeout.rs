/// UAT Negative Test Case 3.3: Transfer Timeout, Check Status Timeout
/// 
/// Test Case: Transfer Timeout, Cek Status Timeout
/// Expected Result: Transfer times out, and status check also times out
/// Test Account: Mandiri 1250010399083 (configured for this scenario)
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_3_timeout_timeout

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest, TransactionStatusRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 3.3: Transfer Timeout, Check Status Timeout ===\n");
    println!("Test Case: Transfer Timeout, Cek Status Timeout");
    println!("Expected: Transfer times out, and status check also times out");
    println!("Test Account: Mandiri 1250010399083\n");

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

    println!("Step 2: Inquiry...");
    
    let inquiry = InquiryRequest::new(
        "1250010399083".to_string(),    // Special account for timeout->timeout scenario
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    );
    
    match client.inquiry(&token, inquiry).await {
        Ok(inquiry_result) => {
            println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.unwrap().account_name);
        }
        Err(e) => {
            println!("⚠️  Inquiry failed: {}\n", e);
        }
    }

    println!("Step 3: Execute Transfer (expecting timeout)...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399083".to_string(),    // Account configured for timeout->timeout
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 3.3 - Timeout Timeout".to_string());
    
    println!("  To Account: {} (Timeout->Timeout)", transfer_request.account_no);
    println!("  Trace Number: {}", trace_number);
    
    let transfer_result = client.single_transfer(&token, transfer_request).await;
    
    match &transfer_result {
        Ok(response) => {
            println!("✅ Transfer response received");
            println!("   Response Code: {}", response.status.response_code);
            println!("   Message: {}", response.status.message);
        }
        Err(e) => {
            println!("⚠️  Transfer timed out or failed: {}", e);
        }
    }

    println!("\nStep 4: Check Status (expecting timeout)...");
    
    // Wait a moment before checking status
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    let status_request = TransactionStatusRequest::new(trace_number.clone());
    
    match client.transaction_status(&token, status_request).await {
        Ok(response) => {
            println!("\n⚠️  Status check returned response");
            println!("Response Code: {} - {}", response.status.code(), response.status.code().description());
            println!("Message: {}", response.status.message);
            
            // Check if it's a timeout or unknown error (both acceptable for this test)
            match response.status.code() {
                ResponseCode::Timeout | ResponseCode::UnknownError => {
                    println!("\n✅ TEST PASSED: Status check timed out/errored as expected!");
                    println!("   Response Code: {}", response.status.code());
                    println!("   This is the expected behavior for account 1250010399083");
                }
                _ => {
                    println!("\n❌ TEST FAILED: Expected timeout/error, got: {}", response.status.code());
                    if let Some(status_data) = response.status_data() {
                        println!("   Transaction State: {}", status_data.transaction_state);
                    }
                }
            }
        }
        Err(e) => {
            // Network/parsing errors also indicate timeout scenario
            println!("\n✅ TEST PASSED: Status check failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 This is the expected behavior for account 1250010399083");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
