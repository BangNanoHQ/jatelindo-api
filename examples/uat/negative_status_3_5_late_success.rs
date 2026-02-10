/// UAT Negative Test Case 3.5: Transfer Late 120 Seconds, Check Status Success
/// 
/// Test Case: Transfer Late 120 Second, Cek Status Sukses
/// Expected Result: Transfer takes > 120 seconds, but status check shows success
/// Test Account: Mandiri 1250010399086 (configured for this scenario)
/// 
/// Usage:
///   cargo run --example uat/negative_status_3_5_late_success

use jatelindo_api::{Credentials, InquiryRequest, InquiryResponse, SingleTransferRequest, SingleTransferResponse, TransactionStatusRequest, TransactionStatusResponse};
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
    
    println!("=== UAT Negative Test 3.5: Transfer Late 120s, Check Status Success ===\n");
    println!("Test Case: Transfer Late 120 Second, Cek Status Sukses");
    println!("Expected: Transfer takes > 120 seconds, but status check shows success");
    println!("Test Account: Mandiri 1250010399086\n");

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

    println!("Step 2: Inquiry...");
    
    let inquiry = InquiryRequest::new(
        "1250010399086".to_string(),    // Special account for late->success scenario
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

    if inquiry_response.is_success() {
        let account_name = inquiry_response
            .inquiry_info
            .as_ref()
            .map(|v| v.account_name.as_str())
            .unwrap_or("<unknown>");
        println!("✅ Account verified: {}\n", account_name);
    } else {
        println!("⚠️  Inquiry rejected: {}\n", inquiry_response.status.code());
    }

    println!("Step 3: Execute Transfer (expecting late response)...");
    println!("⏰ This may take over 120 seconds...\n");
    
    let trace_number = format!("{}", chrono::Utc::now().timestamp());
    let transfer_request = SingleTransferRequest::new(
        "1250010399086".to_string(),    // Account configured for late->success
        trace_number.clone(),
        10000,
        3,
        "08123456789".to_string(),
        "Lionel Messi".to_string(),
    )
    .with_description("UAT Negative Test 3.5 - Late Success".to_string());
    
    println!("  To Account: {} (Late->Success)", transfer_request.account_no);
    println!("  Trace Number: {}", trace_number);
    
    let start_time = std::time::Instant::now();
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
        let response_result = ureq::post(&transfer_url)
            .set("APIKey", &api_key)
            .set("RequestAuth", &transfer_request_auth)
            .set("Authorization", &format!("Bearer {}", token_for_request))
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&transfer_form_data);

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

    let elapsed = start_time.elapsed();
    
    println!("\n⏱️  Transfer took {:.2} seconds", elapsed.as_secs_f64());
    
    println!("\n--- RESPONSE (single transfer raw) ---");
    println!("{}", raw_transfer_body);

    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw_transfer_body) {
        println!("\n--- RESPONSE (single transfer pretty JSON) ---");
        println!("{}", serde_json::to_string_pretty(&json)?);
    }

    let transfer_response: SingleTransferResponse = serde_json::from_str(&raw_transfer_body)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    if transfer_response.is_success() {
        println!("✅ Transfer response received");
    } else {
        println!("⚠️  Transfer rejected or timed out (as expected for scenario)");
    }
    println!("   Response Code: {}", transfer_response.status.code());
    println!("   Message: {}", transfer_response.status.message);

    println!("\nStep 4: Check Status (expecting success)...");
    println!("⏰ Waiting for transaction to complete (may take up to 150 seconds)...\n");
    
    // For late transfers, we need to poll the status multiple times
    let mut attempts = 0;
    let max_attempts = 3;
    let mut success = false;
    
    while attempts < max_attempts {
        attempts += 1;

        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        
        println!("  Attempt {}/{}: Checking status...", attempts, max_attempts);
        
        let status_request = TransactionStatusRequest::new(trace_number.clone());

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

        if let Some(status_data) = status_response.status_data() {
            println!("    State: {}", status_data.transaction_state);

            if status_data.transaction_state == "PROCESSED" {
                println!("\n✅ TEST PASSED: Transfer was late but eventually succeeded");
                println!("   Transaction completed after {} status checks", attempts);
                println!("   This is the expected behavior for account 1250010399086");
                println!("\nTransaction Status:");
                println!("  Trace Number: {}", status_data.trace_number);
                println!("  Transaction Number: {}", status_data.transaction_number);
                println!("  Date: {}", status_data.transaction_date);
                println!("  Description: {}", status_data.description);
                success = true;
                break;
            } else if status_data.transaction_state == "PENDING" {
                println!("    Still pending, will retry...");
            } else {
                println!("    Unexpected state: {}", status_data.transaction_state);
            }
        } else {
            println!("    Response Code: {} - {}", status_response.status.code(), status_response.status.message);
        }
    }
    
    if !success {
        println!("\n⚠️  TEST INCOMPLETE: Transaction did not complete within {} attempts", max_attempts);
        println!("   The transaction may still be processing");
        println!("   Try checking status manually with the trace number: {}", trace_number);
    }

    println!("\n=== Test Completed ===");
    Ok(())
}
