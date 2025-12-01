/// UAT Positive Test Case 3: Transaction History
/// 
/// Test Case: Verify successful retrieval of transaction history
/// Expected Result: Transaction history retrieved successfully
/// 
/// Usage:
///   cargo run --example uat/positive_03_transaction_history

use jatelindo_api::{Credentials, JatelindoClient, TransactionHistoryRequest};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 3: Transaction History ===\n");
    println!("Test Case: Verify successful transaction history retrieval");
    println!("Expected: Transaction history retrieved successfully\n");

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

    println!("Step 2: Get Transaction History (last 30 days)...");
    
    let end_date = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let start_date = (chrono::Utc::now() - chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    
    let request = TransactionHistoryRequest::new(start_date.clone(), end_date.clone());
    
    match client.transaction_history(&token, request).await {
        Ok(response) => {
            println!("\n✅ TEST PASSED: Transaction history retrieved!");
            
            let transactions = response.transactions();
            println!("\nDate Range: {} to {}", start_date, end_date);
            println!("Total Transactions: {}", transactions.len());
            
            if !transactions.is_empty() {
                println!("\nSample Transaction:");
                let tx = &transactions[0];
                println!("  Transaction Number: {}", tx.transaction_number);
                println!("  Trace Number: {}", tx.trace_number);
                println!("  Date: {}", tx.transaction_date);
                println!("  Type: {}", tx.transaction_type.name);
                println!("  Amount: {}", tx.amount);
            }
            
            println!("\nResponse Code: {}", response.status.response_code);
            println!("Message: {}", response.status.message);
        }
        Err(e) => {
            println!("\n❌ TEST FAILED: Transaction history request failed!");
            println!("Error: {}", e);
            return Err(e.into());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
