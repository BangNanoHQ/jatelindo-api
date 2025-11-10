# Jatelindo API Examples

This directory contains individual examples for each API endpoint. Each example can be run independently to test specific functionality.

## Setup

Before running any examples, set your credentials as environment variables:

```bash
export JATELINDO_API_KEY="your_api_key"
export JATELINDO_USERNAME="your_username"
export JATELINDO_PASSWORD="your_password"
export JATELINDO_SECRET="your_secret"
```

Alternatively, you can modify the example files to hardcode your credentials (not recommended for production).

## Examples

### 01. Login
Test authentication and session token retrieval.

```bash
cargo run --example 01_login
```

**What it does:**
- Authenticates with the API
- Retrieves a session token
- Displays token information

**Expected output:**
- ✅ Login successful
- Session token (truncated)
- Response status

---

### 02. Balance Inquiry
Check your account balance.

```bash
cargo run --example 02_balance_inquiry
```

**What it does:**
- Logs in
- Retrieves account balance
- Displays balance and account information

**Expected output:**
- ✅ Account balance
- Reserved amount
- Member and account details

---

### 03. Transaction History
Retrieve transaction history for a date range.

```bash
cargo run --example 03_transaction_history
```

**What it does:**
- Logs in
- Fetches transactions between specified dates
- Lists all transactions with details

**Expected output:**
- List of transactions
- Transaction details (number, amount, date, parties)

**Note:** Modify the date range in the example file as needed.

---

### 04. Inquiry
Verify a destination account before transfer.

```bash
cargo run --example 04_inquiry
```

**What it does:**
- Logs in
- Verifies destination account
- Retrieves account holder name and bank info

**Expected output:**
- ✅ Account verification
- Account holder name
- Bank name
- Admin fee
- Reference ID

**Note:** Replace the account number, channel ID, and other details in the example file.

---

### 05. Single Transfer
Execute a transfer to a single destination.

```bash
cargo run --example 05_single_transfer
```

**⚠️ WARNING:** This example is **DISABLED by default** for safety!

**What it does:**
- Logs in
- Executes a transfer
- Returns transaction details

**To enable:**
1. Open `examples/05_single_transfer.rs`
2. Uncomment the transfer execution code
3. Replace test values with real data
4. Run with caution!

**Expected output:**
- ✅ Transfer submitted
- Transaction number
- Trace number
- Admin fee
- Status (may need checking)

---

### 06. Transaction Status
Check the status of a previously submitted transaction.

```bash
export TRACE_NUMBER="your_trace_number"
cargo run --example 06_transaction_status
```

**What it does:**
- Logs in
- Checks transaction status by trace number
- Displays current state

**Expected output:**
- ✅ Transaction status
- State (PROCESSED, PENDING, FAILED)
- Transaction details

**Note:** Set the `TRACE_NUMBER` environment variable or modify the example file.

---

### 07. Complete Flow
Demonstrates a complete transfer workflow.

```bash
cargo run --example 07_complete_flow
```

**What it does:**
- Logs in
- Checks balance
- Verifies destination account
- (Transfer disabled for safety)

**Expected output:**
- Step-by-step execution
- Balance check
- Account verification

---

## Running All Examples

To test all examples in sequence:

```bash
# Set credentials first
export JATELINDO_API_KEY="..."
export JATELINDO_USERNAME="..."
export JATELINDO_PASSWORD="..."
export JATELINDO_SECRET="..."

# Run each example
cargo run --example 01_login
cargo run --example 02_balance_inquiry
cargo run --example 03_transaction_history
cargo run --example 04_inquiry
# Skip 05 (transfer) for safety
cargo run --example 06_transaction_status  # Set TRACE_NUMBER first
cargo run --example 07_complete_flow
```

## Testing Strategy

### Recommended Testing Order:

1. **Start with Login** (`01_login`)
   - Verify credentials work
   - Confirm you can get a token

2. **Check Balance** (`02_balance_inquiry`)
   - Verify you have sufficient funds
   - Confirm account is active

3. **View History** (`03_transaction_history`)
   - See past transactions
   - Verify API access

4. **Test Inquiry** (`04_inquiry`)
   - Use a known test account
   - Verify account validation works

5. **Test Transfer** (`05_single_transfer`)
   - **Use small amounts first!**
   - Transfer to your own account if possible
   - Verify trace number is unique

6. **Check Status** (`06_transaction_status`)
   - Use trace number from step 5
   - Verify status checking works

## Common Issues

### Authentication Errors
```
Error: Authentication failed
```
**Solution:** Check your credentials are correct and not expired.

### Invalid Account
```
Error: S14 - INVALID_ACCOUNT
```
**Solution:** Verify the account number and channel ID are correct.

### Duplicate Transaction
```
Error: P16 - DUPLICATE_TRANSACTION
```
**Solution:** Use a unique trace number for each transfer.

### Insufficient Balance
```
Error: Transaction failed
```
**Solution:** Check your balance with example 02.

## Channel IDs Reference

Common channel IDs for testing:

- `1` - Fello
- `2` - Bank Permata
- `3` - Bank Mandiri
- `4` - Bank Central Asia (BCA)
- `5` - Bank BNI
- `6` - Bank BRI
- `901` - DANA
- `902` - ShopeePay
- `903` - GoPay
- `904` - OVO

See the main README.md for the complete list.

## Safety Tips

1. **Always test with small amounts first**
2. **Use development environment for testing**
3. **Keep trace numbers unique**
4. **Verify account details before transfer**
5. **Check transaction status for pending transfers**
6. **Never commit credentials to version control**

## Debugging

Enable debug logging:

```bash
RUST_LOG=debug cargo run --example 01_login
```

This will show detailed HTTP requests and responses.

## Next Steps

After testing all examples:

1. Integrate the library into your application
2. Add error handling for your use case
3. Implement retry logic if needed
4. Add logging and monitoring
5. Test in production environment (carefully!)
