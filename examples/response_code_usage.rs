//! Example demonstrating ResponseCode enum usage
//!
//! This example shows how to use the ResponseCode enum to handle
//! API responses in a type-safe way.

use jatelindo_api::{Credentials, JatelindoClient, ResponseCode};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenvy::from_filename(".env.dev").ok();

    println!("=== ResponseCode Enum Usage Example ===\n");

    // Initialize client
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    let client = JatelindoClient::development(credentials)?;

    // Login
    println!("Step 1: Login...");
    let token = client.login().await?;
    println!("✅ Login successful\n");

    // Get balance
    println!("Step 2: Balance Inquiry...");
    let balance_response = client.balance_inquiry(&token).await?;

    // Using the enum-based API
    let response_code = balance_response.status.code();
    
    println!("Response Code (enum): {:?}", response_code);
    println!("Response Code (string): {}", response_code.to_code());
    println!("Response Code (display): {}", response_code);
    println!("Description: {}", response_code.description());
    
    // Check response status using enum methods
    println!("\n--- Status Checks ---");
    println!("Is success? {}", response_code.is_success());
    println!("Is error? {}", response_code.is_error());
    println!("Needs status check? {}", response_code.needs_status_check());

    // Pattern matching on the enum
    println!("\n--- Pattern Matching ---");
    match response_code {
        ResponseCode::Processed => {
            println!("✅ Transaction completed successfully!");
            if let Some(data) = balance_response.balance_data() {
                println!("   Balance: {}", data.account_balance);
            }
        }
        ResponseCode::Requested => {
            println!("⏳ Transaction received, checking status...");
        }
        ResponseCode::Timeout => {
            println!("⏱️  Request timed out, will check status");
        }
        ResponseCode::UnknownError => {
            println!("⚠️  Unknown error, will check status");
        }
        ResponseCode::InvalidAccount | ResponseCode::InactiveAccount => {
            println!("❌ Account validation failed");
        }
        ResponseCode::DuplicateTransaction => {
            println!("⚠️  Duplicate transaction detected");
        }
        _ => {
            println!("ℹ️  Other response: {}", response_code);
        }
    }

    // Using Status helper methods
    println!("\n--- Status Helper Methods ---");
    println!("status.is_success(): {}", balance_response.status.is_success());
    println!("status.is_error(): {}", balance_response.status.is_error());
    println!("status.needs_status_check(): {}", balance_response.status.needs_status_check());

    // Comparing response codes
    println!("\n--- Response Code Comparison ---");
    if response_code == ResponseCode::Processed {
        println!("Response code is exactly Processed (A00)");
    }

    // Creating response codes from strings
    println!("\n--- Creating from Strings ---");
    let codes = vec!["A00", "E18", "E99", "S14", "P16", "D14", "UNKNOWN"];
    for code_str in codes {
        let code = ResponseCode::from_code(code_str);
        println!("{:20} -> {}", code_str, code);
    }

    println!("\n=== Example Completed ===");
    Ok(())
}
