# Quick Start Guide - Testing Individual Endpoints

## 📋 Overview

I've created **7 isolated example files** so you can test each API endpoint independently. Each example is self-contained and can be run separately.

## 🚀 Quick Setup

```bash
# 1. Set your credentials
export JATELINDO_API_KEY="your_api_key"
export JATELINDO_USERNAME="your_username"  
export JATELINDO_PASSWORD="your_password"
export JATELINDO_SECRET="your_secret"

# 2. Run any example
cargo run --example 01_login
```

## 📝 Available Examples

| Example | File | Purpose | Safe to Run |
|---------|------|---------|-------------|
| **01** | `01_login.rs` | Test authentication | ✅ Yes |
| **02** | `02_balance_inquiry.rs` | Check account balance | ✅ Yes |
| **03** | `03_transaction_history.rs` | View past transactions | ✅ Yes |
| **04** | `04_inquiry.rs` | Verify destination account | ✅ Yes |
| **05** | `05_single_transfer.rs` | Execute transfer | ⚠️ Disabled by default |
| **06** | `06_transaction_status.rs` | Check transaction status | ✅ Yes |
| **07** | `07_complete_flow.rs` | Full workflow demo | ✅ Yes |

## 🎯 Testing Workflow

### Step 1: Test Authentication
```bash
cargo run --example 01_login
```
**Expected:** ✅ Login successful + session token

### Step 2: Check Your Balance
```bash
cargo run --example 02_balance_inquiry
```
**Expected:** ✅ Account balance displayed

### Step 3: View Transaction History
```bash
cargo run --example 03_transaction_history
```
**Expected:** ✅ List of past transactions

### Step 4: Test Account Inquiry
```bash
cargo run --example 04_inquiry
```
**Note:** Edit the file to use a real account number first!

### Step 5: Test Transfer (Optional)
```bash
# Edit 05_single_transfer.rs first:
# 1. Uncomment the transfer code
# 2. Replace test values with real data
# 3. Use a SMALL amount for testing!
cargo run --example 05_single_transfer
```

### Step 6: Check Transaction Status
```bash
export TRACE_NUMBER="your_trace_number_from_step_5"
cargo run --example 06_transaction_status
```

## 🔍 What Each Example Shows

### 01_login.rs
```
=== Jatelindo API - Login Example ===

Creating client for development environment...
Attempting login...

✅ Login successful!

Session Token (first 50 chars):
  eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9u...
  ... (200 more characters)

Response Status:
  Code: A00
  Message: PROCESSED
  Description: Transaction completed
```

### 02_balance_inquiry.rs
```
=== Jatelindo API - Balance Inquiry Example ===

Step 1: Logging in...
✅ Login successful

Step 2: Checking account balance...

✅ Balance inquiry successful!

📊 Account Information:
  ┌─────────────────────────────────────────
  │ Member: Merchant JPA
  │ Username: 1112007
  ├─────────────────────────────────────────
  │ Account: Rekening Pooling Partner
  │ Account ID: 3
  ├─────────────────────────────────────────
  │ 💰 Account Balance: Rp.18.494.716,00
  │ 🔒 Reserved Amount: Rp.-1.532.555,00
  └─────────────────────────────────────────
```

### 04_inquiry.rs
```
=== Jatelindo API - Account Inquiry Example ===

Step 1: Logging in...
✅ Login successful

Step 2: Performing account inquiry...

✅ Inquiry successful!

🏦 Account Information:
  ┌─────────────────────────────────────────
  │ Account Holder: CATUR NUGROHO
  │ Account Number: 140397
  │ Bank: BANK CENTRAL ASIA
  │ Admin Fee: IDR 6500
  └─────────────────────────────────────────

📝 Reference ID: 122a8810-a939-11ec-89ec-024290aa468c
```

## 🛠️ Customizing Examples

Each example file can be edited to test different scenarios:

### Change Account Number (04_inquiry.rs)
```rust
let inquiry_request = InquiryRequest::new(
    "YOUR_ACCOUNT_NUMBER".to_string(),  // ← Change this
    100000,
    4,  // Channel ID
    "08123456789".to_string(),
    "Recipient Name".to_string(),
);
```

### Change Date Range (03_transaction_history.rs)
```rust
let request = TransactionHistoryRequest::new(
    "2024-11-01".to_string(),  // ← From date
    "2024-11-10".to_string(),  // ← To date
);
```

### Change Transfer Amount (05_single_transfer.rs)
```rust
let transfer_request = SingleTransferRequest::new(
    "1234567890".to_string(),
    format!("TRACE{}", chrono::Utc::now().timestamp()),
    10000,  // ← Amount in IDR (10,000 = Rp 10.000)
    4,
    "08123456789".to_string(),
    "John Doe".to_string(),
);
```

## ⚠️ Safety Notes

1. **Example 05 (Transfer) is disabled by default**
   - You must manually uncomment the code to enable it
   - Always test with small amounts first!
   - Use unique trace numbers for each transfer

2. **Test in development environment first**
   - All examples use `JatelindoClient::development()`
   - Switch to `production()` only when ready

3. **Never commit credentials**
   - Use environment variables
   - Add `.env` to `.gitignore` if using dotenv

## 🐛 Troubleshooting

### "Authentication failed"
- Check your credentials are correct
- Verify API key is not expired
- Ensure you're using the right environment (dev/prod)

### "Invalid account number"
- Verify the account number format
- Check the channel ID matches the bank
- Ensure the account is active

### "Duplicate transaction"
- Use a unique trace number for each transfer
- Trace numbers must be unique across all time

### Example won't compile
```bash
# Clean and rebuild
cargo clean
cargo build --examples
```

## 📚 Additional Resources

- **Full API Documentation:** See `README.md`
- **Development Guide:** See `DEVELOPMENT.md`
- **Implementation Details:** See `IMPLEMENTATION_SUMMARY.md`
- **Examples README:** See `examples/README.md`

## ✅ Verification Checklist

Before deploying to production:

- [ ] All examples run successfully
- [ ] Login works with your credentials
- [ ] Balance inquiry returns correct data
- [ ] Transaction history shows past transactions
- [ ] Inquiry validates accounts correctly
- [ ] Transfer works with small test amounts
- [ ] Transaction status checking works
- [ ] Error handling works as expected

## 🎉 You're Ready!

Once all examples work, you can integrate the library into your application. The examples show you exactly how to use each endpoint!
