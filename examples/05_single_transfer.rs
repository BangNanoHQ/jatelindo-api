/// Example: Single Transfer
/// 
/// This example demonstrates how to execute a transfer to a single destination.
/// 
/// ⚠️  WARNING: This will execute a REAL transfer if you use real credentials!
/// ⚠️  Make sure to test with small amounts first!
/// 
/// Usage:
///   cargo run --example 05_single_transfer

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, SingleTransferRequest};
use std::env;
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== Jatelindo API - Single Transfer Example ===\n");
    println!("⚠️  WARNING: This will execute a REAL transfer!");
    println!("⚠️  Make sure you're using test credentials or small amounts!\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    // Step 1: Login
    println!("Step 1: Logging in...");
    let token = client.login().await?;
    println!("✅ Login successful\n");

    // Step 2: Inquiry (required before transfer)
    println!("Step 2: Performing inquiry (required before transfer)...\n");
    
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

    // Step 3: Execute Transfer
    println!("Step 3: Executing transfer...\n");
    
    // Create transfer request using valid test account from docs
    // Test account: Mandiri 1250010399080 (Lionel Messi)
    // Note: traceNumber must be max 19 numeric characters
    let trace_number = format!("{}", chrono::Utc::now().timestamp()); // Unix timestamp (numeric only)
    let transfer_request = SingleTransferRequest::new(
        "1250010399080".to_string(),        // Valid Mandiri test account
        trace_number.clone(),               // Unique numeric trace number
        10000,                              // Amount (IDR 10,000 for testing)
        3,                                  // Channel ID (3 = Mandiri)
        "08123456789".to_string(),          // Phone number
        "Lionel Messi".to_string(),         // Recipient name (must match account holder)
    )
    .with_description("Test transfer from Rust SDK".to_string())
    .with_email("test@example.com".to_string());
    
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
    
    // Execute the transfer (enabled for sandbox testing)
    println!("🚀 Executing transfer in sandbox environment...\n");
    
    match client.single_transfer(&token, transfer_request).await {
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
                if let Some(admin) = &data.customer_admin {
                    println!("  │ Admin Fee: IDR {}", admin);
                }
                println!("  └─────────────────────────────────────────");
            }
            
            println!("\nResponse Status:");
            println!("  Code: {}", response.status.response_code);
            println!("  Message: {}", response.status.message);
            println!("  Description: {}", response.status.description);
            
            if response.needs_status_check() {
                println!("\n⏳ Transaction status: PENDING");
                println!("💡 Use example 06_transaction_status to check the final status");
                println!("   Trace Number: {}", trace_number);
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

    println!("\n=== Example completed ===");
    Ok(())
}
