/// UAT Positive Test Case 5: Transfer
/// 
/// Test Case: Verify successful transfer execution
/// Expected Result: Transfer executed successfully
/// Test Account: Mandiri 1250010399080
/// 
/// ⚠️  WARNING: This will execute a REAL transfer in sandbox!
/// 
/// Usage:
///   cargo run --example uat/positive_05_transfer

use jatelindo_api::{Credentials, InquiryRequest, InquiryResponse, JatelindoClient, LoginResponse, SingleTransferRequest, SingleTransferResponse};
use jatelindo_api::auth::generate_request_auth;
use jatelindo_api::config::endpoints;
use jatelindo_api::Config;
use serde_json;
use std::collections::BTreeMap;
use std::env;
use ureq;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("=== UAT Positive Test 5: Transfer ===\n");
    println!("Test Case: Verify successful transfer execution");
    println!("Expected: Transfer executed successfully");
    println!("Test Account: Mandiri 1250010399080");
    println!("⚠️  WARNING: This will execute a REAL transfer in sandbox!\n");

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

    println!("Step 2: Inquiry (required before transfer)...");
    
    let inquiry = InquiryRequest::new(
        "1250010399080".to_string(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    );

    let inquiry_url = config.endpoint(endpoints::INQUIRY)?.to_string();
    let inquiry_form_data = serde_urlencoded::to_string(&inquiry)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut inquiry_params = BTreeMap::new();
    inquiry_params.insert("accountNo".to_string(), inquiry.account_no.clone());
    inquiry_params.insert("amount".to_string(), inquiry.amount.to_string());
    inquiry_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    inquiry_params.insert("channelId".to_string(), inquiry.channel_id.to_string());
    if let Some(desc) = &inquiry.description {
        inquiry_params.insert("description".to_string(), desc.clone());
    }
    if let Some(email) = &inquiry.email {
        inquiry_params.insert("email".to_string(), email.clone());
    }
    inquiry_params.insert("name".to_string(), inquiry.name.clone());
    inquiry_params.insert("phoneNo".to_string(), inquiry.phone_no.clone());
    inquiry_params.insert("token".to_string(), token.clone());

    let inquiry_request_auth = generate_request_auth(&credentials_for_logging.hashed_secret(), &inquiry_params)?;

    println!("\n--- REQUEST (inquiry) ---");
    println!("POST {}", inquiry_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  RequestAuth: {}", inquiry_request_auth);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", inquiry_form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let raw_inquiry_body = tokio::task::spawn_blocking(move || {
        let response = ureq::post(&inquiry_url)
            .set("APIKey", &api_key)
            .set("RequestAuth", &inquiry_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&inquiry_form_data)
            .map_err(|e| format!("ureq request failed: {}", e))?;

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (inquiry raw) ---");
    println!("{}", raw_inquiry_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_inquiry_body) {
        println!("\n--- RESPONSE (inquiry pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let inquiry_result: InquiryResponse = serde_json::from_str(&raw_inquiry_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if !inquiry_result.is_success() {
        println!("❌ Inquiry failed");
        println!("Response Code: {}", inquiry_result.status.response_code);
        println!("Message: {}", inquiry_result.status.message);
        println!("Description: {}", inquiry_result.status.description);
        return Err("Inquiry failed".into());
    }

    let account_name = inquiry_result
        .inquiry_info
        .as_ref()
        .map(|v| v.account_name.as_str())
        .unwrap_or("<unknown>");

    println!("✅ Account verified: {}\n", account_name);

    println!("Step 3: Execute Transfer...");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399080".to_string(),        // Valid Mandiri test account
        trace_number.clone(),               // Unique trace number
        10000,                              // Amount (IDR 10,000)
        3,                                  // Channel ID (3 = Mandiri)
        "08123456789".to_string(),          // Phone number
        "Lionel Messi".to_string(),         // Recipient name (must match account holder)
    )
    .with_description("UAT Positive Test - Transfer".to_string())
    .with_email("uat@test.com".to_string());
    
    println!("  To Account: {}", transfer_request.account_no);
    println!("  Amount: IDR {}", transfer_request.amount);
    println!("  Trace Number: {}", transfer_request.trace_number);

    let transfer_url = config.endpoint(endpoints::SINGLE_TRANSFER)?.to_string();
    let transfer_form_data = serde_urlencoded::to_string(&transfer_request)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut transfer_params = BTreeMap::new();
    transfer_params.insert("accountNo".to_string(), transfer_request.account_no.clone());
    transfer_params.insert("amount".to_string(), transfer_request.amount.to_string());
    transfer_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    transfer_params.insert("channelId".to_string(), transfer_request.channel_id.to_string());
    if let Some(desc) = &transfer_request.description {
        transfer_params.insert("description".to_string(), desc.clone());
    }
    if let Some(email) = &transfer_request.email {
        transfer_params.insert("email".to_string(), email.clone());
    }
    transfer_params.insert("name".to_string(), transfer_request.name.clone());
    transfer_params.insert("phoneNo".to_string(), transfer_request.phone_no.clone());
    transfer_params.insert("token".to_string(), token.clone());
    transfer_params.insert("traceNumber".to_string(), transfer_request.trace_number.clone());

    let transfer_request_auth = generate_request_auth(&credentials_for_logging.hashed_secret(), &transfer_params)?;

    println!("\n--- REQUEST (single transfer) ---");
    println!("POST {}", transfer_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  RequestAuth: {}", transfer_request_auth);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", transfer_form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let raw_transfer_body = tokio::task::spawn_blocking(move || {
        let response = ureq::post(&transfer_url)
            .set("APIKey", &api_key)
            .set("RequestAuth", &transfer_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&transfer_form_data)
            .map_err(|e| format!("ureq request failed: {}", e))?;

        response
            .into_string()
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))??;

    println!("\n--- RESPONSE (single transfer raw) ---");
    println!("{}", raw_transfer_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_transfer_body) {
        println!("\n--- RESPONSE (single transfer pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let response: SingleTransferResponse = serde_json::from_str(&raw_transfer_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if !response.is_success() {
        println!("\n❌ TEST FAILED: Transfer failed!");
        println!("Response Code: {}", response.status.response_code);
        println!("Message: {}", response.status.message);
        println!("Description: {}", response.status.description);
        return Err("Transfer failed".into());
    }

    println!("\n✅ TEST PASSED: Transfer submitted!");

    if let Some(data) = response.disbursement_data() {
        println!("\nTransfer Information:");
        println!("  Transaction Number: {}", data.transaction_number);
        println!("  Trace Number: {}", data.trace_number);
        println!("  Type: {}", data.transaction_type.name);
        println!("  To: {} - {}", data.destination_account.bank_name, data.destination_account.account_no);
    }

    println!("\nResponse Code: {}", response.status.code());
    println!("Message: {}", response.status.message);

    if response.needs_status_check() {
        println!("\n⏳ Transaction pending - use positive_06_check_status to verify");
        println!("   Trace Number: {}", trace_number);
    }

    // Keep client instantiation so the example remains consistent with other UAT files.
    let _ = client;

    println!("\n=== Test Completed ===");
    Ok(())
}
