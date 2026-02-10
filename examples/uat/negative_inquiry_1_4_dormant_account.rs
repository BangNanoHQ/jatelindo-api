/// UAT Negative Test Case 1.4: Inquiry - Dormant Account
/// 
/// Test Case: Dormant account number (Inquiry)
/// Expected Result: Inquiry fails with dormant account error
/// Test Account: Mandiri 1250010399088 (Dormant)
/// 
/// Usage:
///   cargo run --example uat/negative_inquiry_1_4_dormant_account

use jatelindo_api::{Credentials, InquiryRequest, InquiryResponse, ResponseCode};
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
    
    println!("=== UAT Negative Test 1.4: Inquiry - Dormant Account ===\n");
    println!("Test Case: Dormant account number (Inquiry)");
    println!("Expected: Inquiry fails with dormant account error");
    println!("Test Account: Mandiri 1250010399088 (Dormant)\n");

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

    println!("Step 2: Perform Inquiry with Dormant Account...");
    
    // Test data from UAT document - Dormant account number for inquiry
    let inquiry_request = InquiryRequest::new(
        "1250010399088".to_string(),    // Dormant Mandiri account (from UAT doc)
        50000,                          // Amount (IDR 50,000)
        3,                              // Channel ID (3 = Mandiri)
        "08123456789".to_string(),      // Phone number
        "Test User".to_string(),        // Name
    )
    .with_description("UAT Negative Test 1.4 - Dormant Account".to_string());
    
    println!("  Account Number: {} (DORMANT)", inquiry_request.account_no);
    println!("  Amount: IDR {}", inquiry_request.amount);
    println!("  Channel ID: {} (Mandiri)", inquiry_request.channel_id);

    let inquiry_url = config.endpoint(endpoints::INQUIRY)?.to_string();
    let inquiry_form_data = serde_urlencoded::to_string(&inquiry_request)
        .map_err(|e| format!("Form encoding error: {}", e))?;

    let mut inquiry_params = BTreeMap::new();
    inquiry_params.insert("accountNo".to_string(), inquiry_request.account_no.clone());
    inquiry_params.insert("amount".to_string(), inquiry_request.amount.to_string());
    inquiry_params.insert("APIKey".to_string(), credentials_for_logging.api_key.clone());
    inquiry_params.insert("channelId".to_string(), inquiry_request.channel_id.to_string());
    if let Some(desc) = &inquiry_request.description {
        inquiry_params.insert("description".to_string(), desc.clone());
    }
    if let Some(email) = &inquiry_request.email {
        inquiry_params.insert("email".to_string(), email.clone());
    }
    inquiry_params.insert("name".to_string(), inquiry_request.name.clone());
    inquiry_params.insert("phoneNo".to_string(), inquiry_request.phone_no.clone());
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

    if inquiry_response.is_success() {
        println!("\n❌ TEST FAILED: Inquiry succeeded (unexpected)");
        println!("Response Code: {}", inquiry_response.status.code());
        println!("Message: {}", inquiry_response.status.message);
        println!("Description: {}", inquiry_response.status.description);
    } else {
        println!("\n✅ Inquiry rejected (expected for dormant account)");
        println!("Response Code: {}", inquiry_response.status.code());
        println!("Message: {}", inquiry_response.status.message);
        println!("Description: {}", inquiry_response.status.description);
    }

    match inquiry_response.status.code() {
        ResponseCode::UnknownError | ResponseCode::InactiveAccount => {
            println!("\n✅ TEST PASSED: Dormant account properly rejected");
            println!("   Response: {}", inquiry_response.status.code());
        }
        _ => {
            println!("\n❌ TEST FAILED: Unexpected response code");
            println!("   Expected: UnknownError (E99) or InactiveAccount (S14)");
            println!("   Got: {}", inquiry_response.status.code());
        }
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
