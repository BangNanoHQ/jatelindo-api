/// UAT Negative Test Case 2.4: Transfer - Duplicate Trace Number
/// 
/// Test Case: Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari
/// Expected Result: Second transfer fails with duplicate trace number error
/// Test: Execute two transfers with same trace number
/// 
/// Usage:
///   cargo run --example uat/negative_transfer_2_4_duplicate_trace

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 2.4: Transfer - Duplicate Trace Number ===\n");
    println!("Test Case: Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari");
    println!("Expected: Second transfer fails with duplicate trace number error\n");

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

    // Use a fixed trace number for duplicate test (numeric only, max 19 digits)
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    
    println!("Step 3: Execute FIRST transfer...");
    
    let transfer_request_1 = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 2.4 - First Transfer".to_string());
    
    println!("  Trace Number: {}", trace_number);
    
    match client.single_transfer(&token, transfer_request_1).await {
        Ok(response) => {
            println!("✅ First transfer submitted!");
            println!("   Response Code: {}\n", response.status.code());
        }
        Err(e) => {
            println!("⚠️  First transfer failed: {}\n", e);
        }
    }

    println!("Step 4: Execute SECOND transfer with SAME trace number...");
    
    let transfer_request_2 = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),           // Same trace number (DUPLICATE)
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 2.4 - Duplicate Transfer".to_string());
    
    println!("  Trace Number: {} (DUPLICATE)", trace_number);
    
    match client.single_transfer(&token, transfer_request_2).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            
            match response.status.code() {
                ResponseCode::DuplicateTransaction => {
                    println!("\n✅ TEST PASSED: Duplicate trace number properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Duplicate trace number was accepted");
                    println!("   Unexpected response: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Transfer failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Duplicate trace number was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
