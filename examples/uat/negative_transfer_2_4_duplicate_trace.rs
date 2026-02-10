/// UAT Negative Test Case 2.4: Transfer - Duplicate Trace Number
/// 
/// Test Case: Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari
/// Expected Result: Second transfer fails with duplicate trace number error
/// Test: Execute two transfers with same trace number
/// 
/// Usage:
///   cargo run --example uat/negative_transfer_2_4_duplicate_trace

use jatelindo_api::{Credentials, InquiryRequest, InquiryResponse, ResponseCode, SingleTransferRequest, SingleTransferResponse};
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
    
    println!("=== UAT Negative Test 2.4: Transfer - Duplicate Trace Number ===\n");
    println!("Test Case: Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari");
    println!("Expected: Second transfer fails with duplicate trace number error\n");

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
        let response_result = ureq::post(&inquiry_url)
            .set("APIKey", &api_key)
            .set("RequestAuth", &inquiry_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&inquiry_form_data);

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

    println!("\n--- RESPONSE (inquiry raw) ---");
    println!("{}", raw_inquiry_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_inquiry_body) {
        println!("\n--- RESPONSE (inquiry pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let inquiry_response: InquiryResponse = serde_json::from_str(&raw_inquiry_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if !inquiry_response.is_success() {
        println!("❌ Inquiry failed!");
        println!("Response Code: {}", inquiry_response.status.code());
        println!("Message: {}", inquiry_response.status.message);
        println!("Description: {}", inquiry_response.status.description);
        return Err("Inquiry failed".into());
    }

    let account_name = inquiry_response
        .inquiry_info
        .as_ref()
        .map(|v| v.account_name.as_str())
        .unwrap_or("<unknown>");
    println!("✅ Account verified: {}\n", account_name);

    // Use a fixed trace number for duplicate test (numeric only, max 19 digits)
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    
    println!("Step 3: Execute FIRST transfer...");
    
    let transfer_request_1 = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 2.4 - First Transfer".to_string());
    
    println!("  Trace Number: {}", trace_number);

    let transfer_url = config.endpoint(endpoints::SINGLE_TRANSFER)?.to_string();
    let transfer_1_form_data = serde_urlencoded::to_string(&transfer_request_1)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut transfer_1_params = BTreeMap::new();
    transfer_1_params.insert("accountNo".to_string(), transfer_request_1.account_no.clone());
    transfer_1_params.insert("amount".to_string(), transfer_request_1.amount.to_string());
    transfer_1_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    transfer_1_params.insert("channelId".to_string(), transfer_request_1.channel_id.to_string());
    if let Some(desc) = &transfer_request_1.description {
        transfer_1_params.insert("description".to_string(), desc.clone());
    }
    if let Some(email) = &transfer_request_1.email {
        transfer_1_params.insert("email".to_string(), email.clone());
    }
    transfer_1_params.insert("name".to_string(), transfer_request_1.name.clone());
    transfer_1_params.insert("phoneNo".to_string(), transfer_request_1.phone_no.clone());
    transfer_1_params.insert("token".to_string(), token.clone());
    transfer_1_params.insert("traceNumber".to_string(), transfer_request_1.trace_number.clone());

    let transfer_1_request_auth = generate_request_auth(&credentials_for_logging.hashed_secret(), &transfer_1_params)?;

    println!("\n--- REQUEST (single transfer #1) ---");
    println!("POST {}", transfer_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  RequestAuth: {}", transfer_1_request_auth);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", transfer_1_form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let transfer_url_for_request = transfer_url.clone();
    let raw_transfer_1_body = tokio::task::spawn_blocking(move || {
        let response_result = ureq::post(&transfer_url_for_request)
            .set("APIKey", &api_key)
            .set("RequestAuth", &transfer_1_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&transfer_1_form_data);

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

    println!("\n--- RESPONSE (single transfer #1 raw) ---");
    println!("{}", raw_transfer_1_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_transfer_1_body) {
        println!("\n--- RESPONSE (single transfer #1 pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    match serde_json::from_str::<SingleTransferResponse>(&raw_transfer_1_body) {
        Ok(response) => {
            if response.is_success() {
                println!("✅ First transfer submitted!");
            } else {
                println!("⚠️  First transfer rejected!");
            }
            println!("   Response Code: {}\n", response.status.code());
        }
        Err(e) => {
            println!("⚠️  First transfer response parse failed: {}\n", e);
        }
    }

    println!("Step 4: Execute SECOND transfer with SAME trace number...");
    
    let transfer_request_2 = SingleTransferRequest::new(
        "1250010399080".to_string(),
        trace_number.clone(),           // Same trace number (DUPLICATE)
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 2.4 - Duplicate Transfer".to_string());
    
    println!("  Trace Number: {} (DUPLICATE)", trace_number);

    let transfer_2_form_data = serde_urlencoded::to_string(&transfer_request_2)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut transfer_2_params = BTreeMap::new();
    transfer_2_params.insert("accountNo".to_string(), transfer_request_2.account_no.clone());
    transfer_2_params.insert("amount".to_string(), transfer_request_2.amount.to_string());
    transfer_2_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    transfer_2_params.insert("channelId".to_string(), transfer_request_2.channel_id.to_string());
    if let Some(desc) = &transfer_request_2.description {
        transfer_2_params.insert("description".to_string(), desc.clone());
    }
    if let Some(email) = &transfer_request_2.email {
        transfer_2_params.insert("email".to_string(), email.clone());
    }
    transfer_2_params.insert("name".to_string(), transfer_request_2.name.clone());
    transfer_2_params.insert("phoneNo".to_string(), transfer_request_2.phone_no.clone());
    transfer_2_params.insert("token".to_string(), token.clone());
    transfer_2_params.insert("traceNumber".to_string(), transfer_request_2.trace_number.clone());

    let transfer_2_request_auth = generate_request_auth(&credentials_for_logging.hashed_secret(), &transfer_2_params)?;

    println!("\n--- REQUEST (single transfer #2) ---");
    println!("POST {}", transfer_url);
    println!("Headers:");
    println!("  APIKey: {}", credentials_for_logging.api_key);
    println!("  RequestAuth: {}", transfer_2_request_auth);
    println!("  Authorization: Bearer {}", token);
    println!("Body (x-www-form-urlencoded):");
    println!("  {}", transfer_2_form_data);

    let api_key = credentials_for_logging.api_key.clone();
    let token_for_request = token.clone();
    let transfer_url_for_request = transfer_url.clone();
    let raw_transfer_2_body = tokio::task::spawn_blocking(move || {
        let response_result = ureq::post(&transfer_url_for_request)
            .set("APIKey", &api_key)
            .set("RequestAuth", &transfer_2_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&transfer_2_form_data);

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

    println!("\n--- RESPONSE (single transfer #2 raw) ---");
    println!("{}", raw_transfer_2_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_transfer_2_body) {
        println!("\n--- RESPONSE (single transfer #2 pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let transfer_2_response: SingleTransferResponse = serde_json::from_str(&raw_transfer_2_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if transfer_2_response.is_success() {
        println!("\n⚠️  TEST RESULT: Request returned success (unexpected)");
    }
    println!("Response Code: {}", transfer_2_response.status.code());
    println!("Message: {}", transfer_2_response.status.message);

    match transfer_2_response.status.code() {
        ResponseCode::DuplicateTransaction => {
            println!("\n✅ TEST PASSED: Duplicate trace number properly rejected");
            println!("   Response: {}", transfer_2_response.status.code());
        }
        _ => {
            println!("\n❌ TEST FAILED: Duplicate trace number was accepted");
            println!("   Unexpected response: {}", transfer_2_response.status.code());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
