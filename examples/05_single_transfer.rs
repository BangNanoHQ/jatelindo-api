/// Example: Single Transfer
/// 
/// This example demonstrates how to execute a transfer to a single destination.
/// 
/// ⚠️  WARNING: This will execute a REAL transfer if you use real credentials!
/// ⚠️  Make sure to test with small amounts first!
/// 
/// Usage:
///   cargo run --example 05_single_transfer

use jatelindo_api::{Credentials, JatelindoClient, SingleTransferRequest};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file if it exists
    let _ = dotenvy::dotenv();
    
    println!("=== Jatelindo API - Single Transfer Example ===\n");
    println!("⚠️  WARNING: This will execute a REAL transfer!");
    println!("⚠️  Make sure you're using test credentials or small amounts!\n");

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

    // Step 2: Execute Transfer
    println!("Step 2: Executing transfer...\n");
    
    // Create transfer request
    // ⚠️ Replace these values with actual data
    let transfer_request = SingleTransferRequest::new(
        "1234567890".to_string(),           // Destination account number
        format!("TRACE{}", chrono::Utc::now().timestamp()), // Unique trace number
        10000,                              // Amount (IDR 10,000 for testing)
        4,                                  // Channel ID (4 = BCA)
        "08123456789".to_string(),          // Phone number
        "John Doe".to_string(),             // Recipient name
    )
    .with_description("Test transfer".to_string())
    .with_email("recipient@example.com".to_string());
    
    println!("Transfer Details:");
    println!("  ┌─────────────────────────────────────────");
    println!("  │ To Account: {}", transfer_request.account_no);
    println!("  │ Amount: IDR {}", transfer_request.amount);
    println!("  │ Channel ID: {}", transfer_request.channel_id);
    println!("  │ Trace Number: {}", transfer_request.trace_number);
    println!("  │ Recipient: {}", transfer_request.name);
    println!("  │ Phone: {}", transfer_request.phone_no);
    if let Some(desc) = &transfer_request.description {
        println!("  │ Description: {}", desc);
    }
    println!("  └─────────────────────────────────────────\n");
    
    // Uncomment the following lines to actually execute the transfer
    // Comment them out by default for safety
    
    println!("🛑 Transfer execution is DISABLED by default for safety.");
    println!("To enable, uncomment the transfer code in this example file.\n");
    
    /*
    match client.single_transfer(transfer_request).await {
        Ok(response) => {
            println!("✅ Transfer submitted!");
            
            if let Some(data) = response.disbursement_data() {
                println!("\n📤 Transfer Information:");
                println!("  ┌─────────────────────────────────────────");
                println!("  │ Transaction Number: {}", data.transaction_number);
                println!("  │ Trace Number: {}", data.trace_number);
                println!("  │ Type: {}", data.transaction_type.name);
                println!("  ├─────────────────────────────────────────");
                println!("  │ From: {} ({})", data.source_account.from_name, data.source_account.from_username);
                println!("  │ To: {} - {}", data.destination_account.bank_name, data.destination_account.account_no);
                println!("  ├─────────────────────────────────────────");
                println!("  │ Admin Fee: IDR {}", data.customer_admin);
                println!("  └─────────────────────────────────────────");
            }
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
            println!("  Description: {}", response.status.description);
            
            if response.needs_status_check() {
                println!("\n⏳ Transaction status: PENDING");
                println!("💡 Use example 06_transaction_status to check the final status");
                println!("   Trace Number: {}", transfer_request.trace_number);
            } else {
                println!("\n✅ Transaction completed immediately");
            }
        }
        Err(e) => {
            println!("❌ Transfer failed!");
            println!("Error: {}", e);
            println!("\n💡 Common reasons for failure:");
            println!("  - Insufficient balance");
            println!("  - Invalid account number");
            println!("  - Duplicate trace number");
            println!("  - Amount below/above limits");
            return Err(e.into());
        }
    }
    */

    println!("\n=== Example completed ===");
    Ok(())
}
