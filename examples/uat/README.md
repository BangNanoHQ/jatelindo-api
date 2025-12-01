# UAT Test Scripts

User Acceptance Testing (UAT) scripts for Jatelindo Transfer API based on the official UAT document.

## Overview

This directory contains comprehensive test scripts covering all test cases from the UAT document:
- **6 Positive Tests**: Verify normal operation flows
- **4 Inquiry Negative Tests**: Test error handling for account inquiries
- **5 Transfer Negative Tests**: Test error handling for transfers
- **5 Status Check Negative Tests**: Test timeout and status scenarios

## Prerequisites

1. Set up your `.env.dev` file with valid credentials:
   ```bash
   JATELINDO_API_KEY=your_api_key
   JATELINDO_USERNAME=your_username
   JATELINDO_PASSWORD=your_password
   JATELINDO_SECRET=your_secret
   ```

2. Ensure you're using the development/sandbox environment

## Test Account Information

### Valid Test Accounts
- **Mandiri**: 1250010399080
- **BCA**: 7890654041
- **BNI**: 0449544599
- **DANA**: 081234000001

### Special Test Accounts (for negative tests)
- **Invalid Account**: 1250010399081 (Mandiri)
- **Inactive Account**: 1250010399084 (Mandiri)
- **Dormant (Inquiry)**: 1250010399088 (Mandiri)
- **Dormant (Transfer)**: 1250010399089 (Mandiri)
- **Timeout→Success**: 1250010399082 (Mandiri)
- **Timeout→Timeout**: 1250010399083 (Mandiri)
- **Timeout→Failed**: 1250010399087 (Mandiri)
- **Late→Success**: 1250010399086 (Mandiri)

## Running Tests

### Positive Tests

#### Test 1: Login
```bash
cargo run --example uat/positive_01_login
```
Verifies successful authentication and token retrieval.

#### Test 2: Balance Inquiry
```bash
cargo run --example uat/positive_02_balance_inquiry
```
Verifies account balance can be retrieved.

#### Test 3: Transaction History
```bash
cargo run --example uat/positive_03_transaction_history
```
Verifies transaction history retrieval for date range.

#### Test 4: Inquiry
```bash
cargo run --example uat/positive_04_inquiry
```
Verifies account inquiry with valid Mandiri account (1250010399080).

#### Test 5: Transfer
```bash
cargo run --example uat/positive_05_transfer
```
⚠️ **WARNING**: Executes a real transfer in sandbox!
Verifies successful transfer to Mandiri account (1250010399080).

#### Test 6: Check Status
```bash
cargo run --example uat/positive_06_check_status
```
Verifies transaction status check. Set `UAT_TRACE_NUMBER` env var or edit the file with a valid trace number.

### Negative Tests - Inquiry

#### Test 1.1: Invalid Account Number
```bash
cargo run --example uat/negative_inquiry_1_1_invalid_account
```
Tests inquiry with invalid account (1250010399081). Expected: Error.

#### Test 1.2: Invalid Channel ID
```bash
cargo run --example uat/negative_inquiry_1_2_invalid_channel
```
Tests inquiry with invalid channel ID (999). Expected: Error.

#### Test 1.3: Inactive Account
```bash
cargo run --example uat/negative_inquiry_1_3_inactive_account
```
Tests inquiry with inactive account (1250010399084). Expected: Error.

#### Test 1.4: Dormant Account
```bash
cargo run --example uat/negative_inquiry_1_4_dormant_account
```
Tests inquiry with dormant account (1250010399088). Expected: Error.

### Negative Tests - Transfer

#### Test 2.1: Below Minimum Amount
```bash
cargo run --example uat/negative_transfer_2_1_below_minimum
```
Tests transfer with amount < 5,000 to BCA account. Expected: Error.

#### Test 2.2: Above Maximum Amount
```bash
cargo run --example uat/negative_transfer_2_2_above_maximum
```
Tests transfer with amount > 150,000,000 to BCA account. Expected: Error.

#### Test 2.3: Different Token
```bash
cargo run --example uat/negative_transfer_2_3_different_token
```
Tests transfer with invalid/expired token. Expected: Error.

#### Test 2.4: Duplicate Trace Number
```bash
cargo run --example uat/negative_transfer_2_4_duplicate_trace
```
Tests two transfers with same trace number in one day. Expected: Second transfer fails.

#### Test 2.5: Dormant Account (Transfer)
```bash
cargo run --example uat/negative_transfer_2_5_dormant_account
```
Tests transfer to dormant account (1250010399089). Expected: Error.

### Negative Tests - Check Status

#### Test 3.1: Invalid Trace Number
```bash
cargo run --example uat/negative_status_3_1_invalid_trace
```
Tests status check with non-existent trace number. Expected: Error (S84).

#### Test 3.2: Transfer Timeout, Status Success
```bash
cargo run --example uat/negative_status_3_2_timeout_success
```
Tests scenario where transfer times out but eventually succeeds (1250010399082).

#### Test 3.3: Transfer Timeout, Status Timeout
```bash
cargo run --example uat/negative_status_3_3_timeout_timeout
```
Tests scenario where both transfer and status check timeout (1250010399083).

#### Test 3.4: Transfer Timeout, Status Failed
```bash
cargo run --example uat/negative_status_3_4_timeout_failed
```
Tests scenario where transfer times out and eventually fails (1250010399087).

#### Test 3.5: Transfer Late, Status Success
```bash
cargo run --example uat/negative_status_3_5_late_success
```
Tests scenario where transfer takes > 120 seconds but succeeds (1250010399086).
⏰ **Note**: This test may take over 2 minutes to complete.

## Test Execution Tips

1. **Run tests sequentially**: Some tests may affect account states
2. **Check logs**: Each test provides detailed output about the test scenario
3. **Verify results**: Tests indicate PASS/FAIL based on expected behavior
4. **Timeout tests**: Tests 3.2-3.5 involve timing scenarios and may take longer

## Test Results Documentation

After running tests, document results in the UAT document:
- Mark test status (✅ Pass / ❌ Fail)
- Record test date
- Note tester name
- Capture any relevant screenshots or logs

## Channel IDs Reference

- `2` = BCA
- `3` = Mandiri
- `4` = BNI
- Other channel IDs as per API documentation

## Support

For issues or questions about these tests, refer to:
- Main API documentation in `/docs`
- UAT document: `/docs/Dokumen Hasil UAT.md`
- Example scripts in `/examples`
