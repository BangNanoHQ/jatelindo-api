/// UAT Positive Test Case 3: Transaction History
/// 
/// Test Case: Verify successful retrieval of transaction history
/// Expected Result: Transaction history retrieved successfully
/// 
/// Usage:
///   cargo run --example uat/positive_03_transaction_history
 
use jatelindo_api::{Credentials, JatelindoClient, LoginResponse, TransactionHistoryRequest, TransactionHistoryResponse};
use jatelindo_api::config::endpoints;
use jatelindo_api::Config;
use serde_json;
use std::env;
use ureq;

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
    let credentials_for_logging = credentials.clone();

    let client = JatelindoClient::development(credentials)?;

    println!("Step 1: Login...");

    let config = Config::development()?;
    let login_url = config.endpoint(endpoints::LOGIN)?.to_string();
    let login_api_key = credentials_for_logging.api_key.clone();
    let login_basic_auth = credentials_for_logging.basic_auth();

    println!("\n--- REQUEST (login) ---");
    println!("POST {}", login_url);
    println!("Headers:");
    println!("  APIKey: {}", login_api_key);
    println!("  Authorization: Basic {}", login_basic_auth);
    println!("Body: <empty>");

    let login_raw_response_body = tokio::task::spawn_blocking(move || {
        let response = ureq::post(&login_url)
            .set("APIKey", &login_api_key)
            .set("Authorization", &format!("Basic {}", login_basic_auth))
            .set("Content-Length", "0")
            .call()
            .map_err(|e| format!("ureq request failed: {}", e))?;

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (login raw) ---");
    println!("{}", login_raw_response_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&login_raw_response_body) {
        println!("\n--- RESPONSE (login pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let login_response: LoginResponse = serde_json::from_str(&login_raw_response_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if !login_response.is_success() {
        println!("\n❌ TEST FAILED: Login failed!");
        println!("Response Code: {}", login_response.status.response_code);
        println!("Message: {}", login_response.status.message);
        println!("Description: {}", login_response.status.description);
        return Err("Login failed".into());
    }

    let token = login_response
        .token()
        .ok_or_else(|| "Login response missing token".to_string())?
        .to_string();

    println!("✅ Login successful\n");

    println!("Step 2: Get Transaction History (last 30 days)...");
    
    let end_date = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let start_date = (chrono::Utc::now() - chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    
    let request = TransactionHistoryRequest::new(start_date.clone(), end_date.clone());

    let history_url = config.endpoint(endpoints::TRANSACTION_HISTORY)?.to_string();
    let form_data = serde_urlencoded::to_string(&request)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    println!("\n--- REQUEST (transaction history) ---");
    println!("POST {}", history_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let raw_history_body = tokio::task::spawn_blocking(move || {
        let response = ureq::post(&history_url)
            .set("APIKey", &api_key)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&form_data)
            .map_err(|e| format!("ureq request failed: {}", e))?;

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (transaction history raw) ---");
    println!("{}", raw_history_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_history_body) {
        println!("\n--- RESPONSE (transaction history pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let response: TransactionHistoryResponse = serde_json::from_str(&raw_history_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if !response.is_success() {
        println!("\n❌ TEST FAILED: Transaction history request failed!");
        println!("Response Code: {}", response.status.response_code);
        println!("Message: {}", response.status.message);
        println!("Description: {}", response.status.description);
        return Err("Transaction history request failed".into());
    }

    println!("\n✅ TEST PASSED: Transaction history retrieved!");
     
    let transactions = response.transactions();
    println!("\nDate Range: {} to {}", start_date, end_date);
    println!("Total Transactions: {}", transactions.len());
     
    if !transactions.is_empty() {
        let display_count = std::cmp::min(10, transactions.len());
        println!("\nShowing {} most recent transactions:", display_count);
        println!("{}", "=".repeat(80));
         
        for (i, tx) in transactions.iter().take(display_count).enumerate() {
            println!("\nTransaction #{}", i + 1);
            println!("  Transaction Number: {}", tx.transaction_number);
            println!("  Trace Number: {}", tx.trace_number);
            println!("  Date: {}", tx.transaction_date);
            println!("  Type: {}", tx.transaction_type.name);
            println!("  Amount: {}", tx.amount);
            println!("  Description: {}", tx.description);
        }
        println!("\n{}", "=".repeat(80));
    }
     
    println!("\nResponse Code: {}", response.status.code());
    println!("Message: {}", response.status.message);

    // Keep client instantiation so the example remains consistent with other UAT files.
    let _ = client;

    println!("\n=== Test Completed ===");
    Ok(())
}
