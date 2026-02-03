/// Validation Script - Test Your Credentials
/// 
/// This script validates your development credentials by testing all endpoints
/// with the actual test data provided by Jatelindo.
/// 
/// Usage:
///   cargo run --example 00_validate_credentials

use jatelindo_api::{
    Credentials, InquiryRequest, JatelindoClient, TransactionHistoryRequest,
};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║   Jatelindo API - Credential Validation Script           ║");
    println!("╚═══════════════════════════════════════════════════════════╝\n");

    // Load credentials from environment variables or use defaults
    let credentials = Credentials::new(
        env::var("JATELINDO_API_KEY")
            .unwrap_or_else(|_| "534715a1-348e-11ee-80e3-00259064666c".to_string()),
        env::var("JATELINDO_USERNAME")
            .unwrap_or_else(|_| "devids".to_string()),
        env::var("JATELINDO_PASSWORD")
            .unwrap_or_else(|_| "dlijlk125".to_string()),
        env::var("JATELINDO_SECRET")
            .unwrap_or_else(|_| "uihjbmn1281AS8sh1".to_string()),
    );

    println!("📋 Using Development Credentials:");
    println!("   URL: https://dev-transferonline.fello.id:14890");
    println!("   Username: devids");
    println!("   API Key: 534715a1-...666c\n");

    let client = JatelindoClient::development(credentials)?;

    // Test 1: Login
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 1: LOGIN");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let token = match client.login().await {
        Ok(token) => {
            println!("✅ LOGIN SUCCESSFUL");
            println!("   Token: {}...", &token[..50.min(token.len())]);
            token
        }
        Err(e) => {
            println!("❌ LOGIN FAILED: {}", e);
            println!("\n⚠️  Cannot proceed without login. Please check:");
            println!("   1. Your IP is whitelisted with Jatelindo");
            println!("   2. Credentials are correct");
            println!("   3. Development server is accessible");
            return Err(e.into());
        }
    };

    // Test 2: Balance Inquiry
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 2: BALANCE INQUIRY");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    match client.balance_inquiry(&token).await {
        Ok(response) => {
            println!("✅ BALANCE INQUIRY SUCCESSFUL");
            if let Some(data) = response.balance_data() {
                println!("   Account: {}", data.member.name);
                println!("   Balance: {}", data.account_balance);
                println!("   Reserved: {}", data.reserved_amount);
            }
        }
        Err(e) => {
            println!("❌ BALANCE INQUIRY FAILED: {}", e);
        }
    }

    // Test 3: Transaction History
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 3: TRANSACTION HISTORY");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let history_request = TransactionHistoryRequest::new(
        "2024-01-01".to_string(),
        "2024-12-31".to_string(),
    );
    
    match client.transaction_history(&token, history_request).await {
        Ok(response) => {
            println!("✅ TRANSACTION HISTORY SUCCESSFUL");
            println!("   Found {} transaction(s)", response.transactions().len());
        }
        Err(e) => {
            println!("❌ TRANSACTION HISTORY FAILED: {}", e);
        }
    }

    // Test 4: Inquiry - Mandiri Account (Valid)
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 4: INQUIRY - Valid Mandiri Account");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let inquiry_mandiri = InquiryRequest::new(
        "1250010399080".to_string(),  // Valid Mandiri account
        50000,                         // IDR 50,000
        3,                             // Channel 3 = Mandiri
        "08123456789".to_string(),
        "Test User".to_string(),
    )
    .with_description("Test inquiry".to_string());
    
    match client.inquiry(&token, inquiry_mandiri).await {
        Ok(response) => {
            println!("✅ INQUIRY SUCCESSFUL");
            println!("   Account Holder: {}", response.inquiry_info.as_ref().unwrap().account_name);
            println!("   Bank: {}", response.inquiry_info.as_ref().unwrap().bank_name);
            println!("   Account Number: {}", response.inquiry_info.as_ref().unwrap().account_no);
            if let Some(admin) = &response.inquiry_info.as_ref().unwrap().customer_admin {
                println!("   Admin Fee: IDR {}", admin);
            }
            println!("   Reference ID: {}", response.reference_id.unwrap_or_default());
        }
        Err(e) => {
            println!("❌ INQUIRY FAILED: {}", e);
            println!("   This might be expected if the test account is not active");
        }
    }

    // Test 5: Inquiry - BCA Account (Valid)
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 5: INQUIRY - Valid BCA Account");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let inquiry_bca = InquiryRequest::new(
        "7890654041".to_string(),     // Valid BCA account
        50000,                         // IDR 50,000
        4,                             // Channel 4 = BCA
        "08123456789".to_string(),
        "Test User".to_string(),
    )
    .with_description("Test inquiry".to_string());
    
    match client.inquiry(&token, inquiry_bca).await {
        Ok(response) => {
            println!("✅ INQUIRY SUCCESSFUL");
            println!("   Account Holder: {}", response.inquiry_info.as_ref().unwrap().account_name);
            println!("   Bank: {}", response.inquiry_info.as_ref().unwrap().bank_name);
            println!("   Account Number: {}", response.inquiry_info.as_ref().unwrap().account_no);
            if let Some(admin) = &response.inquiry_info.as_ref().unwrap().customer_admin {
                println!("   Admin Fee: IDR {}", admin);
            }
        }
        Err(e) => {
            println!("❌ INQUIRY FAILED: {}", e);
        }
    }

    // Test 6: Inquiry - Invalid Account (Should Fail)
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 6: INQUIRY - Invalid Account (Expected to Fail)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let inquiry_invalid = InquiryRequest::new(
        "1250010399081".to_string(),  // Invalid account
        50000,
        3,                             // Mandiri
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&token, inquiry_invalid).await {
        Ok(_) => {
            println!("⚠️  UNEXPECTED: Invalid account inquiry succeeded");
        }
        Err(e) => {
            println!("✅ EXPECTED FAILURE: {}", e);
            println!("   This is correct - invalid accounts should fail");
        }
    }

    // Test 7: Amount Limits
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Test 7: INQUIRY - Below Minimum Amount (Expected to Fail)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    
    let inquiry_below_limit = InquiryRequest::new(
        "7890654041".to_string(),     // BCA account
        4000,                          // Below 5,000 limit
        4,
        "08123456789".to_string(),
        "Test User".to_string(),
    );
    
    match client.inquiry(&token, inquiry_below_limit).await {
        Ok(_) => {
            println!("⚠️  UNEXPECTED: Below-limit inquiry succeeded");
        }
        Err(e) => {
            println!("✅ EXPECTED FAILURE: {}", e);
            println!("   This is correct - amounts below 5,000 should fail");
        }
    }

    // Summary
    println!("\n╔═══════════════════════════════════════════════════════════╗");
    println!("║                    VALIDATION SUMMARY                     ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    println!("\n✅ Validation Complete!");
    println!("\n📝 Next Steps:");
    println!("   1. If all tests passed → Your implementation is correct!");
    println!("   2. If Login failed → Check IP whitelisting with Jatelindo");
    println!("   3. If Inquiry failed → Test accounts might be inactive");
    println!("   4. Review error messages above for specific issues");
    println!("\n⚠️  Note: Transfer tests are NOT included for safety.");
    println!("   Use example 05_single_transfer.rs for actual transfers.\n");

    Ok(())
}
