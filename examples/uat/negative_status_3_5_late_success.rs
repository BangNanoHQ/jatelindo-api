/// UAT Negative Test Case 3.5: Transfer Late 120 Seconds, Check Status Success
/// 
/// Test Case: Transfer Late 120 Second, Cek Status Sukses
/// Expected Result: Transfer takes > 120 seconds, but status check shows success
/// Test Account: Mandiri 1250010399086 (configured for this scenario)
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_5_late_success

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, SingleTransferRequest, TransactionStatusRequest};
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
            println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.account_name);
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
    
    // Wait a moment before checking status
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    
    let status_request = TransactionStatusRequest::new(trace_number.clone());
    
    match client.transaction_status(&token, status_request).await {
        Ok(response) => {
            println!("\n✅ Status check successful!");
            
            if let Some(status_data) = response.status_data() {
                println!("\nTransaction Status:");
                println!("  Trace Number: {}", status_data.trace_number);
                println!("  State: {}", status_data.transaction_state);
                println!("  Description: {}", status_data.description);
                
                if status_data.transaction_state == "PROCESSED" {
                    println!("\n✅ TEST PASSED: Transfer was late but eventually succeeded");
                    println!("   This is the expected behavior for account 1250010399086");
                } else if status_data.transaction_state == "PENDING" {
                    println!("\n⏳ TEST IN PROGRESS: Transaction still pending");
                    println!("   May need to check status again later");
                } else {
                    println!("\n⚠️  TEST RESULT: State is {}", status_data.transaction_state);
                }
            }
        }
        Err(e) => {
            println!("\n⚠️  Status check failed: {}", e);
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
