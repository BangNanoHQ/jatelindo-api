# UAT Test Scripts Summary

## Created Files

### Positive Tests (6 files)
1. ✅ `positive_01_login.rs` - Login authentication test
2. ✅ `positive_02_balance_inquiry.rs` - Balance inquiry test
3. ✅ `positive_03_transaction_history.rs` - Transaction history test
4. ✅ `positive_04_inquiry.rs` - Account inquiry test (Mandiri 1250010399080)
5. ✅ `positive_05_transfer.rs` - Transfer execution test (Mandiri 1250010399080)
6. ✅ `positive_06_check_status.rs` - Transaction status check test

### Negative Tests - Inquiry (4 files)
1. ✅ `negative_inquiry_1_1_invalid_account.rs` - Invalid account number (1250010399081)
2. ✅ `negative_inquiry_1_2_invalid_channel.rs` - Invalid channel ID (999)
3. ✅ `negative_inquiry_1_3_inactive_account.rs` - Inactive account (1250010399084)
4. ✅ `negative_inquiry_1_4_dormant_account.rs` - Dormant account for inquiry (1250010399088)

### Negative Tests - Transfer (5 files)
1. ✅ `negative_transfer_2_1_below_minimum.rs` - Amount < 5,000 (BCA 7890654041)
2. ✅ `negative_transfer_2_2_above_maximum.rs` - Amount > 150,000,000 (BCA 7890654041)
3. ✅ `negative_transfer_2_3_different_token.rs` - Invalid/expired token
4. ✅ `negative_transfer_2_4_duplicate_trace.rs` - Duplicate trace number in same day
5. ✅ `negative_transfer_2_5_dormant_account.rs` - Dormant account for transfer (1250010399089)

### Negative Tests - Check Status (5 files)
1. ✅ `negative_status_3_1_invalid_trace.rs` - Invalid trace number
2. ✅ `negative_status_3_2_timeout_success.rs` - Transfer timeout → Status success (1250010399082)
3. ✅ `negative_status_3_3_timeout_timeout.rs` - Transfer timeout → Status timeout (1250010399083)
4. ✅ `negative_status_3_4_timeout_failed.rs` - Transfer timeout → Status failed (1250010399087)
5. ✅ `negative_status_3_5_late_success.rs` - Transfer late 120s → Status success (1250010399086)

### Documentation (2 files)
1. ✅ `README.md` - Comprehensive guide for running all tests
2. ✅ `TEST_SUMMARY.md` - This file

## Total: 21 Test Script Files

## Quick Start

Run all positive tests:
```bash
cargo run --example uat/positive_01_login
cargo run --example uat/positive_02_balance_inquiry
cargo run --example uat/positive_03_transaction_history
cargo run --example uat/positive_04_inquiry
cargo run --example uat/positive_05_transfer
cargo run --example uat/positive_06_check_status
```

Run all inquiry negative tests:
```bash
cargo run --example uat/negative_inquiry_1_1_invalid_account
cargo run --example uat/negative_inquiry_1_2_invalid_channel
cargo run --example uat/negative_inquiry_1_3_inactive_account
cargo run --example uat/negative_inquiry_1_4_dormant_account
```

Run all transfer negative tests:
```bash
cargo run --example uat/negative_transfer_2_1_below_minimum
cargo run --example uat/negative_transfer_2_2_above_maximum
cargo run --example uat/negative_transfer_2_3_different_token
cargo run --example uat/negative_transfer_2_4_duplicate_trace
cargo run --example uat/negative_transfer_2_5_dormant_account
```

Run all status negative tests:
```bash
cargo run --example uat/negative_status_3_1_invalid_trace
cargo run --example uat/negative_status_3_2_timeout_success
cargo run --example uat/negative_status_3_3_timeout_timeout
cargo run --example uat/negative_status_3_4_timeout_failed
cargo run --example uat/negative_status_3_5_late_success
```

## Test Account Mapping

All test scripts use the exact account numbers specified in the UAT document:

| Test Scenario | Account Number | Bank | Purpose |
|--------------|----------------|------|---------|
| Valid transfers | 1250010399080 | Mandiri | Normal operations |
| Valid transfers | 7890654041 | BCA | Normal operations |
| Valid transfers | 0449544599 | BNI | Normal operations |
| Invalid account | 1250010399081 | Mandiri | Should fail |
| Inactive account | 1250010399084 | Mandiri | Should fail |
| Dormant (inquiry) | 1250010399088 | Mandiri | Should fail |
| Dormant (transfer) | 1250010399089 | Mandiri | Should fail |
| Timeout→Success | 1250010399082 | Mandiri | Special behavior |
| Timeout→Timeout | 1250010399083 | Mandiri | Special behavior |
| Timeout→Failed | 1250010399087 | Mandiri | Special behavior |
| Late→Success | 1250010399086 | Mandiri | Special behavior |

## Notes

- All scripts include detailed logging and test result indicators
- Each script validates expected vs actual behavior
- Scripts use `.env.dev` for credentials (development/sandbox only)
- Negative tests properly handle both error responses and exceptions
- All scripts follow the same structure for consistency
