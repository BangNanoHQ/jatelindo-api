/// UAT Negative Test Case 3.1: Check Status - Invalid Trace Number
/// 
/// Test Case: Melakukan Cek Status dengan invalid traceNumber
/// Expected Result: Status check fails with invalid trace number error
/// Test: Use non-existent trace number
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_1_invalid_trace

use jatelindo_api::{Credentials, ResponseCode, TransactionStatusRequest, TransactionStatusResponse};
use jatelindo_api::auth::generate_request_auth;
use jatelindo_api::config::endpoints;
use jatelindo_api::Config;
use jatelindo_api::LoginResponse;
use serde_json;
use std::collections::BTreeMap;
use std::env;
use ureq;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Negative Test 3.1: Check Status - Invalid Trace Number ===\n");
    println!("Test Case: Melakukan Cek Status dengan invalid traceNumber");
    println!("Expected: Status check fails with invalid trace number error\n");

    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );
    let credentials_for_logging = credentials.clone();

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

    println!("Step 2: Check Status with Invalid Trace Number...");
    
    // Use an invalid/non-existent trace number
    let invalid_trace = "9999999999999999999";
    
    println!("  Trace Number: {} (INVALID/NON-EXISTENT)", invalid_trace);
    
    let status_request = TransactionStatusRequest::new(invalid_trace.to_string());

    let status_url = config.endpoint(endpoints::TRANSACTION_STATUS)?.to_string();
    let status_form_data = serde_urlencoded::to_string(&status_request)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut status_params = BTreeMap::new();
    status_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    status_params.insert("token".to_string(), token.clone());
    status_params.insert("traceNumber".to_string(), status_request.trace_number.clone());

    let status_request_auth = generate_request_auth(&credentials_for_logging.hashed_secret(), &status_params)?;

    println!("\n--- REQUEST (transaction status) ---");
    println!("POST {}", status_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  RequestAuth: {}", status_request_auth);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", status_form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let raw_status_body = tokio::task::spawn_blocking(move || {
        let response_result = ureq::post(&status_url)
            .set("APIKey", &api_key)
            .set("RequestAuth", &status_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&status_form_data);

        let response = match response_result {
            Ok(resp) => resp,
            Err(ureq::Error::Status(_status, resp)) => resp,
            Err(e) => return Err(format!("ureq request failed: {}", e)),
        };

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (transaction status raw) ---");
    println!("{}", raw_status_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_status_body) {
        println!("\n--- RESPONSE (transaction status pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let status_response: TransactionStatusResponse = serde_json::from_str(&raw_status_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if status_response.is_success() {
        println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
    } else {
        println!("\n✅ Status check rejected (expected for invalid trace)");
    }

    println!("Response Code: {}", status_response.status.code());
    println!("Message: {}", status_response.status.message);
    println!("Description: {}", status_response.status.description);

    match status_response.status.code() {
        ResponseCode::NoTransaction | ResponseCode::Timeout | ResponseCode::UnknownError => {
            println!("\n✅ TEST PASSED: Invalid trace number properly rejected");
            println!("   Response: {}", status_response.status.code());
        }
        _ => {
            println!("\n❌ TEST FAILED: Unexpected response code");
            println!("   Expected: NoTransaction (S84), Timeout (E18), or UnknownError (E99)");
            println!("   Got: {}", status_response.status.code());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
