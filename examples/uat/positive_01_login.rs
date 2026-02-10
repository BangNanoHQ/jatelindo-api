/// UAT Positive Test Case 1: Login
/// 
/// Test Case: Verify successful login to Jatelindo Transfer API
/// Expected Result: Login successful and session token obtained
/// 
/// Usage:
///   cargo run --example uat/positive_01_login

use jatelindo_api::{Credentials, JatelindoClient, LoginResponse};
use std::env;
use jatelindo_api::Config;
use jatelindo_api::config::endpoints;
use ureq;
use serde_json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 1: Login ===\n");
    println!("Test Case: Verify successful login");
    println!("Expected: Login successful with valid token\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );
    let credentials_for_logging = credentials.clone();

    let client = JatelindoClient::development(credentials)?;

    println!("Executing: Login request...");

    // Log actual request details (login is a POST with no body)
    let config = Config::development()?;
    let url = config.endpoint(endpoints::LOGIN)?;
    let request_url = url.to_string();
    let request_api_key = credentials_for_logging.api_key.clone();
    let request_basic_auth = credentials_for_logging.basic_auth();

    println!("\n--- REQUEST ---");
    println!("POST {}", request_url);
    println!("Headers:");
    println!("  APIKey: {}", request_api_key);
    println!("  Authorization: Basic {}", request_basic_auth);
    println!("Body: <empty>");

    // Execute the login call manually so we can print the raw JSON response.
    let raw_response_body = tokio::task::spawn_blocking(move || {
        let response = ureq::post(&request_url)
            .set("APIKey", &request_api_key)
            .set("Authorization", &format!("Basic {}", request_basic_auth))
            .set("Content-Length", "0")
            .call()
            .map_err(|e| format!("ureq request failed: {}", e))?;

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (raw) ---");
    println!("{}", raw_response_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_response_body) {
        println!("\n--- RESPONSE (pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let login_response: LoginResponse = serde_json::from_str(&raw_response_body)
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

    println!("\n✅ TEST PASSED: Login successful!");
    println!("Token received (length: {} chars)", token.len());
    println!("Token preview: {}...", &token[..token.len().min(30)]);

    // Keep client instantiation so the example remains consistent with other UAT files.
    let _ = client;

    println!("\n=== Test Completed ===");
    Ok(())
}
