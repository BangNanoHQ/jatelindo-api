/// UAT Positive Test Case 6: Check Status
/// 
/// Test Case: Verify successful transaction status check
/// Expected Result: Transaction status retrieved successfully
/// 
/// Note: Replace the trace_number with an actual trace number from a previous transfer
/// 
/// Usage:
///   cargo run --example uat/positive_06_check_status

use jatelindo_api::{Credentials, JatelindoClient, ResponseCode, TransactionStatusRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 6: Check Status ===\n");
    println!("Test Case: Verify successful transaction status check");
    println!("Expected: Transaction status retrieved successfully\n");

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

    println!("Step 2: Check Transaction Status...");
    
    // Replace this with actual trace number from a previous transfer
    let trace_number = env::var("UAT_TRACE_NUMBER")
        .unwrap_or_else(|_| "1764558584".to_string());
    
    println!("  Trace Number: {}", trace_number);
    println!("  💡 Set UAT_TRACE_NUMBER env var or edit this file with actual trace number\n");
    
    let status_request = TransactionStatusRequest::new(trace_number.clone());
    
    match client.transaction_status(&token, status_request).await {
        Ok(response) => {
            println!("\n✅ TEST PASSED: Status check successful!");
            
            if let Some(status_data) = response.status_data() {
                println!("\nTransaction Status:");
                println!("  Trace Number: {}", status_data.trace_number);
                println!("  Transaction Number: {}", status_data.transaction_number);
                
                let status_symbol = match status_data.transaction_state.as_str() {
                    "PROCESSED" => "✅",
                    "PENDING" => "⏳",
                    "FAILED" => "❌",
                    _ => "❓",
                };
                
                println!("  {} State: {}", status_symbol, status_data.transaction_state);
                println!("  Date: {}", status_data.transaction_date);
                println!("  Description: {}", status_data.description);
            }
            
            println!("\nResponse Code: {}", response.status.code());
            println!("Message: {}", response.status.message);
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Status check failed!");
            println!("Error: {}", e);
            println!("\n💡 Make sure to use a valid trace number from a previous transfer");
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
