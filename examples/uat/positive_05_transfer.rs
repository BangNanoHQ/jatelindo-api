/// UAT Positive Test Case 5: Transfer
/// 
/// Test Case: Verify successful transfer execution
/// Expected Result: Transfer executed successfully
/// Test Account: Mandiri 1250010399080
/// 
/// ⚠️  WARNING: This will execute a REAL transfer in sandbox!
/// 
/// Usage:
///   cargo run --example uat/positive_05_transfer

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 5: Transfer ===\n");
    println!("Test Case: Verify successful transfer execution");
    println!("Expected: Transfer executed successfully");
    println!("Test Account: Mandiri 1250010399080");
    println!("⚠️  WARNING: This will execute a REAL transfer in sandbox!\n");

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

    println!("Step 2: Inquiry (required before transfer)...");
    
    let inquiry = InquiryRequest::new(
        "1250010399080".to_string(),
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
            println!("❌ Inquiry failed: {}", e);
            return Err(e.into());
        }
    }

    println!("Step 3: Execute Transfer...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399080".to_string(),        // Valid Mandiri test account
        trace_number.clone(),               // Unique trace number
        10000,                              // Amount (IDR 10,000)
        3,                                  // Channel ID (3 = Mandiri)
        "08123456789".to_string(),          // Phone number
        "Lionel Messi".to_string(),         // Recipient name (must match account holder)
    )
    .with_description("UAT Positive Test - Transfer".to_string())
    .with_email("uat@test.com".to_string());
    
    println!("  To Account: {}", transfer_request.account_no);
    println!("  Amount: IDR {}", transfer_request.amount);
    println!("  Trace Number: {}", transfer_request.trace_number);
    
    match client.single_transfer(&token, transfer_request).await {
        Ok(response) => {
            println!("\n✅ TEST PASSED: Transfer submitted!");
            
            if let Some(data) = response.disbursement_data() {
                println!("\nTransfer Information:");
                println!("  Transaction Number: {}", data.transaction_number);
                println!("  Trace Number: {}", data.trace_number);
                println!("  Type: {}", data.transaction_type.name);
                println!("  To: {} - {}", data.destination_account.bank_name, data.destination_account.account_no);
            }
            
            println!("\nResponse Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            
            if response.needs_status_check() {
                println!("\n⏳ Transaction pending - use positive_06_check_status to verify");
                println!("   Trace Number: {}", trace_number);
            }
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Transfer failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
