use jatelindo_api::{
    Credentials, InquiryRequest, JatelindoClient, SingleTransferRequest,
    TransactionHistoryRequest, TransactionStatusRequest,
};
use dotenvy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env.dev file for safety (development credentials only)
    let _ = dotenvy::from_filename(".env.dev");
    
    // Create credentials from environment variables or .env file
    let credentials = Credentials::new(
        std::env::var("JATELINDO_API_KEY").unwrap_or_else(|_| "your_api_key".to_string()),
        std::env::var("JATELINDO_USERNAME").unwrap_or_else(|_| "your_username".to_string()),
        std::env::var("JATELINDO_PASSWORD").unwrap_or_else(|_| "your_password".to_string()),
        std::env::var("JATELINDO_SECRET").unwrap_or_else(|_| "your_secret".to_string()),
    );

    // Create client for development environment
    let mut client = JatelindoClient::development(credentials)?;

    println!("=== Jatelindo Transfer API Example ===\n");

    // 1. Login
    println!("1. Logging in...");
    let login_response = client.login().await?;
    println!("   ✓ Login successful!");
    println!("   Token: {}...\n", &login_response.token().unwrap()[..20]);

    // 2. Check Balance
    println!("2. Checking balance...");
    let balance = client.balance_inquiry().await?;
    if let Some(data) = balance.balance_data() {
        println!("   ✓ Balance: {}", data.account_balance);
        println!("   Reserved: {}", data.reserved_amount);
        println!("   Account: {}\n", data.member.name);
    }

    // 3. Get Transaction History
    println!("3. Fetching transaction history...");
    let history_request = TransactionHistoryRequest::new(
        "2024-01-01".to_string(),
        "2024-12-31".to_string(),
    );
    
    let history = client.transaction_history(history_request).await?;
    println!("   ✓ Found {} transactions", history.transactions().len());
    
    for (i, tx) in history.transactions().iter().take(3).enumerate() {
        println!("   {}. {} - Amount: {}", 
            i + 1, 
            tx.transaction_number, 
            tx.amount
        );
    }
    println!();

    // 4. Inquiry - Check destination account
    println!("4. Performing inquiry...");
    let inquiry_request = InquiryRequest::new(
        "1250010399080".to_string(),    // Valid Mandiri test account
        10000,                           // Amount in IDR
        3,                               // Channel ID (3 = Mandiri)
        "08123456789".to_string(),       // Phone number
        "Lionel Messi".to_string(),      // Name
    )
    .with_description("Test inquiry".to_string())
    .with_email("test@example.com".to_string());

    match client.inquiry(inquiry_request).await {
        Ok(inquiry_response) => {
            println!("   ✓ Inquiry successful!");
            println!("   Account Name: {}", inquiry_response.inquiry_info.account_name);
            println!("   Bank: {}", inquiry_response.inquiry_info.bank_name);
            if let Some(admin) = &inquiry_response.inquiry_info.customer_admin {
                println!("   Admin Fee: {}", admin);
            }
            println!("   Reference ID: {}\n", inquiry_response.reference_id);
        }
        Err(e) => {
            println!("   ✗ Inquiry failed: {}\n", e);
        }
    }

    // 5. Single Transfer (commented out for safety)
    println!("5. Single Transfer (example - not executed)");
    println!("   To execute a transfer, uncomment the code below:\n");
    
    /*
    let transfer_request = SingleTransferRequest::new(
        "1234567890".to_string(),           // Account number
        "TRACE123456789".to_string(),       // Unique trace number
        100000,                              // Amount
        4,                                   // Channel ID
        "08123456789".to_string(),           // Phone number
        "John Doe".to_string(),              // Name
    )
    .with_description("Payment".to_string());

    let transfer_response = client.single_transfer(transfer_request).await?;
    
    println!("   ✓ Transfer submitted!");
    
    if let Some(data) = transfer_response.disbursement_data() {
        println!("   Transaction Number: {}", data.transaction_number);
        println!("   Trace Number: {}", data.trace_number);
        println!("   Admin Fee: {}", data.customer_admin);
    }

    // 6. Check Transaction Status
    if transfer_response.needs_status_check() {
        println!("\n6. Checking transaction status...");
        
        // Wait a bit before checking status
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        
        let status_request = TransactionStatusRequest::new("TRACE123456789".to_string());
        let status = client.transaction_status(status_request).await?;
        
        if let Some(data) = status.status_data() {
            println!("   ✓ Status: {}", data.transaction_state);
            println!("   Transaction Number: {}", data.transaction_number);
            println!("   Date: {}", data.transaction_date);
        }
    }
    */

    println!("\n=== Example completed successfully! ===");

    Ok(())
}
