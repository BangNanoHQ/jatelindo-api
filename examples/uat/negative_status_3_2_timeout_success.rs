/// UAT Negative Test Case 3.2: Transfer Timeout, Check Status Success
/// 
/// Test Case: Transfer Timeout, Cek Status Sukses
/// Expected Result: Transfer times out, but status check shows success
/// Test Account: Mandiri 1250010399082 (configured for this scenario)
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_2_timeout_success

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest, TransactionStatusRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 3.2: Transfer Timeout, Check Status Success ===\n");
    println!("Test Case: Transfer Timeout, Cek Status Sukses");
    println!("Expected: Transfer times out, but status check shows success");
    println!("Test Account: Mandiri 1250010399082\n");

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
        "1250010399082".to_string(),    // Special account for timeout->success scenario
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
        "1250010399082".to_string(),    // Account configured for timeout->success
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 3.2 - Timeout Success".to_string());
    
    println!("  To Account: {} (Timeout->Success)", transfer_request.account_no);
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

    println!("\nStep 4: Check Status (expecting success)...");
    
    // Wait a moment before checking status
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    let status_request = TransactionStatusRequest::new(trace_number.clone());
    
    match client.transaction_status(&token, status_request).await {
        Ok(response) => {
            println!("\n✅ Status check successful!");
            println!("Response Code: {}", response.status.code());
            
            // Check for success response code
            match response.status.code() {
                ResponseCode::Processed => {
                    if let Some(status_data) = response.status_data() {
                        println!("\nTransaction Status:");
                        println!("  Trace Number: {}", status_data.trace_number);
                        println!("  Transaction Number: {}", status_data.transaction_number);
                        println!("  State: {}", status_data.transaction_state);
                        println!("  Date: {}", status_data.transaction_date);
                        println!("  Description: {}", status_data.description);
                        
                        if status_data.transaction_state == "PROCESSED" {
                            println!("\n✅ TEST PASSED: Transfer timed out but eventually succeeded");
                            println!("   This is the expected behavior for account 1250010399082");
                        } else {
                            println!("\n⚠️  TEST RESULT: State is {}", status_data.transaction_state);
                        }
                    }
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: Processed (A00)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n⚠️  Status check failed: {}", e);
            println!("This may indicate the transfer truly failed");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
