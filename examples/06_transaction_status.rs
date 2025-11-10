/// Example: Check Transaction Status
/// 
/// This example demonstrates how to check the status of a previously submitted transaction.
/// This is especially important for transactions that return A01 (REQUESTED) status.
/// 
/// Usage:
///   cargo run --example 06_transaction_status

use jatelindo_api::{Credentials, JatelindoClient, TransactionStatusRequest};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file if it exists
    let _ = dotenvy::dotenv();
    
    println!("=== Jatelindo API - Transaction Status Example ===\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let mut client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Logging in...");
    client.login().await?;
    println!("✅ Login successful\n");

    // Step 2: Check Transaction Status
    println!("Step 2: Checking transaction status...\n");
    
    // Replace with your actual trace number
    let trace_number = env::var("TRACE_NUMBER")
        .unwrap_or_else(|_| "YOUR_TRACE_NUMBER_HERE".to_string());
    
    if trace_number == "YOUR_TRACE_NUMBER_HERE" {
        println!("⚠️  Please set the TRACE_NUMBER environment variable:");
        println!("   export TRACE_NUMBER=\"your_actual_trace_number\"");
        println!("\nOr modify this example file to hardcode your trace number.\n");
        return Ok(());
    }
    
    let status_request = TransactionStatusRequest::new(trace_number.clone());
    
    println!("Checking status for trace number: {}\n", trace_number);
    
    match client.transaction_status(status_request).await {
        Ok(response) => {
            println!("✅ Status check successful!");
            
            if let Some(status_data) = response.status_data() {
                println!("\n📊 Transaction Status:");
                println!("  ┌─────────────────────────────────────────");
                println!("  │ Trace Number: {}", status_data.trace_number);
                println!("  │ Transaction Number: {}", status_data.transaction_number);
                println!("  ├─────────────────────────────────────────");
                
                // Color-code the status
                let status_symbol = match status_data.transaction_state.as_str() {
                    "PROCESSED" => "✅",
                    "PENDING" => "⏳",
                    "FAILED" => "❌",
                    _ => "❓",
                };
                
                println!("  │ {} State: {}", status_symbol, status_data.transaction_state);
                println!("  │ Date: {}", status_data.transaction_date);
                println!("  │ Description: {}", status_data.description);
                println!("  └─────────────────────────────────────────");
                
                // Provide guidance based on status
                match status_data.transaction_state.as_str() {
                    "PROCESSED" => {
                        println!("\n✅ Transaction completed successfully!");
                    }
                    "PENDING" => {
                        println!("\n⏳ Transaction is still being processed.");
                        println!("💡 Check again in a few moments.");
                    }
                    "FAILED" => {
                        println!("\n❌ Transaction failed.");
                        println!("💡 Check the description for details.");
                    }
                    _ => {
                        println!("\n❓ Unknown transaction state: {}", status_data.transaction_state);
                    }
                }
            }
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
            println!("  Description: {}", response.status.description);
        }
        Err(e) => {
            println!("❌ Status check failed!");
            println!("Error: {}", e);
            println!("\n💡 Common reasons for failure:");
            println!("  - Invalid trace number");
            println!("  - Transaction not found (S84)");
            println!("  - Transaction too old");
            return Err(e.into());
        }
    }

    println!("\n=== Example completed ===");
    Ok(())
}
