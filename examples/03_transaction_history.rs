/// Example: Get Transaction History
/// 
/// This example demonstrates how to retrieve transaction history for a date range.
/// 
/// Usage:
///   cargo run --example 03_transaction_history

use jatelindo_api::{Credentials, JatelindoClient, TransactionHistoryRequest};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Transaction History Example ===\n");

    // Load credentials from environment variables or .env file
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

    // Step 2: Get Transaction History
    println!("Step 2: Fetching transaction history...\n");
    
    // Create request for the last 30 days
    // Adjust these dates as needed (format: YYYY-MM-DD)
    let request = TransactionHistoryRequest::new(
        "2024-01-01".to_string(),
        "2024-12-31".to_string(),
    );
    
    println!("Date range: {} to {}\n", request.from_date, request.to_date);
    
    match client.transaction_history(request).await {
        Ok(response) => {
            println!("✅ Transaction history retrieved!");
            
            let transactions = response.transactions();
            println!("\n📋 Found {} transaction(s)\n", transactions.len());
            
            if transactions.is_empty() {
                println!("No transactions found in this date range.");
            } else {
                for (i, tx) in transactions.iter().enumerate() {
                    println!("Transaction #{}", i + 1);
                    println!("  ┌─────────────────────────────────────────");
                    println!("  │ Transaction Number: {}", tx.transaction_number);
                    println!("  │ Trace Number: {}", tx.trace_number);
                    println!("  │ Date: {}", tx.transaction_date);
                    println!("  ├─────────────────────────────────────────");
                    println!("  │ Type: {}", tx.transaction_type.name);
                    println!("  │ Amount: {}", tx.amount);
                    println!("  │ Description: {}", tx.description);
                    println!("  ├─────────────────────────────────────────");
                    println!("  │ From: {} ({})", tx.source_account.name, tx.source_account.username);
                    println!("  │ To: {} ({})", tx.destination_account.name, tx.destination_account.username);
                    println!("  └─────────────────────────────────────────\n");
                }
            }
            
            println!("Response Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
        }
        Err(e) => {
            println!("❌ Transaction history request failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Example completed ===");
    Ok(())
}
