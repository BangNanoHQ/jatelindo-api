/// UAT Negative Test Case 2.2: Transfer - Above Maximum Amount
/// 
/// Test Case: Melakukan Transfer diatas batas maximum
/// Expected Result: Transfer fails with amount above maximum error
/// Test Account: BCA 7890654041 with amount > 150,000,000
/// 
/// Usage:
///   cargo run --example uat/negative_transfer_2_2_above_maximum

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, ResponseCode, SingleTransferRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 2.2: Transfer - Above Maximum Amount ===\n");
    println!("Test Case: Melakukan Transfer diatas batas maximum");
    println!("Expected: Transfer fails with amount above maximum error");
    println!("Test Account: BCA 7890654041 with amount > 150,000,000\n");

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
        "7890654041".to_string(),       // BCA test account
        160000000,                      // Amount above maximum (> 150,000,000)
        2,                              // Channel ID (2 = BCA)
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&token, inquiry).await {
        Ok(inquiry_result) => {
            println!("✅ Account verified: {}\n", inquiry_result.inquiry_info.unwrap().account_name);
        }
        Err(e) => {
            println!("⚠️  Inquiry failed (may be expected): {}\n", e);
        }
    }

    println!("Step 3: Execute Transfer with Amount Above Maximum...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "7890654041".to_string(),       // BCA test account
        trace_number.clone(),
        160000000,                      // Amount above maximum (> 150,000,000)
        2,                              // Channel ID (2 = BCA)
        "08123456789".to_string(),
        "Test User".to_string(),
    )
    .with_description("UAT Negative Test 2.2 - Above Maximum".to_string());
    
    println!("  To Account: {} (BCA)", transfer_request.account_no);
    println!("  Amount: IDR {} (ABOVE MAXIMUM)", transfer_request.amount);
    println!("  Trace Number: {}", transfer_request.trace_number);
    
    match client.single_transfer(&token, transfer_request).await {
        Ok(response) => {
            println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
            println!("Response Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
            println!("Description: {}", response.status.description);
            
            // Check for amount above limit response
            match response.status.code() {
                ResponseCode::AmountAboveLimit | ResponseCode::TransactionFailed => {
                    println!("\n✅ TEST PASSED: Amount above maximum properly rejected");
                    println!("   Response: {}", response.status.code());
                }
                _ => {
                    println!("\n❌ TEST FAILED: Unexpected response code");
                    println!("   Expected: AmountAboveLimit (T18) or TransactionFailed (T40)");
                    println!("   Got: {}", response.status.code());
                }
            }
        }
        Err(e) => {
            println!("\n✅ TEST PASSED: Transfer failed as expected!");
            println!("Error: {}", e);
            println!("\n💡 Amount above maximum was properly rejected");
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
