/// UAT Negative Test Case 3.5: Transfer Late 120 Seconds, Check Status Success
/// 
/// Test Case: Transfer Late 120 Second, Cek Status Sukses
/// Expected Result: Transfer takes > 120 seconds, but status check shows success
/// Test Account: Mandiri 1250010399086 (configured for this scenario)
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_5_late_success

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest, TransactionStatusRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 3.5: Transfer Late 120s, Check Status Success ===\n");
    println!("Test Case: Transfer Late 120 Second, Cek Status Sukses");
    println!("Expected: Transfer takes > 120 seconds, but status check shows success");
    println!("Test Account: Mandiri 1250010399086\n");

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
        "1250010399086".to_string(),    // Special account for late->success scenario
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

    println!("Step 3: Execute Transfer (expecting late response)...");
    println!("⏰ This may take over 120 seconds...\n");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399086".to_string(),    // Account configured for late->success
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 3.5 - Late Success".to_string());
    
    println!("  To Account: {} (Late->Success)", transfer_request.account_no);
    println!("  Trace Number: {}", trace_number);
    
    let start_time = std::time::Instant::now();
    let transfer_result = client.single_transfer(&token, transfer_request).await;
    let elapsed = start_time.elapsed();
    
    println!("\n⏱️  Transfer took {:.2} seconds", elapsed.as_secs_f64());
    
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
    println!("⏰ Waiting for transaction to complete (may take up to 150 seconds)...\n");
    
    // For late transfers, we need to poll the status multiple times
    let mut attempts = 0;
    let max_attempts = 30; // Check for up to 150 seconds (30 * 5s)
    let mut success = false;
    
    while attempts < max_attempts {
        attempts += 1;
        
        // Wait before checking (5 seconds between checks)
        if attempts > 1 {
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        } else {
            // First check after 10 seconds
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        }
        
        println!("  Attempt {}/{}: Checking status...", attempts, max_attempts);
        
        let status_request = TransactionStatusRequest::new(trace_number.clone());
        
        match client.transaction_status(&token, status_request).await {
            Ok(response) => {
                if let Some(status_data) = response.status_data() {
                    println!("    State: {}", status_data.transaction_state);
                    
                    if status_data.transaction_state == "PROCESSED" {
                        println!("\n✅ TEST PASSED: Transfer was late but eventually succeeded");
                        println!("   Transaction completed after {} status checks", attempts);
                        println!("   This is the expected behavior for account 1250010399086");
                        println!("\nTransaction Status:");
                        println!("  Trace Number: {}", status_data.trace_number);
                        println!("  Transaction Number: {}", status_data.transaction_number);
                        println!("  Date: {}", status_data.transaction_date);
                        println!("  Description: {}", status_data.description);
                        success = true;
                        break;
                    } else if status_data.transaction_state == "PENDING" {
                        println!("    Still pending, will retry...");
                    } else {
                        println!("    Unexpected state: {}", status_data.transaction_state);
                    }
                } else {
                    println!("    Response Code: {} - {}", response.status.code(), response.status.message);
                    // If we get an error response, continue checking
                }
            }
            Err(e) => {
                println!("    Error: {}", e);
                // Continue checking even on errors
            }
        }
    }
    
    if !success {
        println!("\n⚠️  TEST INCOMPLETE: Transaction did not complete within {} attempts", max_attempts);
        println!("   The transaction may still be processing");
        println!("   Try checking status manually with the trace number: {}", trace_number);
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
