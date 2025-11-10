# Changelog

## [Unreleased] - 2024-11-10

### Changed - Updated to Match Postman v2 Collection

#### Field Name Updates
- **Inquiry Request**: Changed `channelID` to `channelId` (lowercase 'd')
- **Transfer Request**: Changed `channelID` to `channelId` (lowercase 'd')

#### RequestAuth Parameter Updates
- **Inquiry**: Now uses `channelId` in RequestAuth hash calculation
- **Transfer**: Now uses `channelId` in RequestAuth hash calculation

#### Files Modified
1. `src/transfer/inquiry.rs` - Updated serde rename from `channelID` to `channelId`
2. `src/transfer/single_transfer.rs` - Updated serde rename from `channelID` to `channelId`
3. `src/client.rs` - Updated RequestAuth params to use `channelId` for both Inquiry and Transfer
4. `API_VERSION_DIFFERENCES.md` - Updated to reflect v2 compatibility
5. `POSTMAN_ANALYSIS_SUMMARY.md` - Updated with current implementation status

### Added
- `src/api_version.rs` - API version enum for future version support
- `API_VERSION_DIFFERENCES.md` - Detailed analysis of API version differences
- `POSTMAN_ANALYSIS_SUMMARY.md` - User-friendly summary of Postman analysis
- `CHANGELOG.md` - This file

### Technical Details

#### Before (Incorrect)
```rust
// Request body serialization
#[serde(rename = "channelID")]  // ❌ Wrong
pub channel_id: u32,

// RequestAuth params
params.insert("channelID".to_string(), ...);  // ❌ Wrong
```

#### After (Correct - Matches Postman v2)
```rust
// Request body serialization
#[serde(rename = "channelId")]  // ✅ Correct
pub channel_id: u32,

// RequestAuth params
params.insert("channelId".to_string(), ...);  // ✅ Correct
```

### Impact

**Breaking Change**: If you were using the previous implementation with API v2, the RequestAuth hash would have been incorrect for Inquiry and Transfer endpoints. This update fixes that issue.

**Compatibility**: 
- ✅ Now fully compatible with Postman v2 collection
- ✅ All 6 endpoints match official API specification
- ✅ All tests passing (17/17)

### Migration Guide

If you have existing code using the old field names, no changes are needed on your side. The field is still accessed as `channel_id` in Rust code:

```rust
// Your code remains the same
let request = InquiryRequest::new(
    account_no,
    amount,
    channel_id,  // ← Still use channel_id in Rust
    phone_no,
    name,
);
```

The change only affects the serialized JSON field name sent to the API.

### Verification

Run the examples to verify everything works:

```bash
# Test login
cargo run --example 01_login

# Test inquiry (critical test for this change)
cargo run --example 04_inquiry

# Test transfer (critical test for this change)
cargo run --example 05_single_transfer
```

### API Version Support

The implementation now matches **Postman v2** collection exactly:

| Endpoint | Field Name | RequestAuth Includes channelId |
|----------|------------|-------------------------------|
| Inquiry | `channelId` | ✅ Yes |
| Transfer | `channelId` | ✅ Yes |

For API v1 support (which excludes `channelId` from RequestAuth), the `ApiVersion` enum is available but not yet integrated. Contact maintainer if v1 support is needed.

## [0.1.0] - 2024-11-10

### Added
- Initial implementation of Jatelindo Transfer API client
- All 6 API endpoints: Login, Balance Inquiry, Transaction History, Inquiry, Single Transfer, Transaction Status
- Comprehensive error handling
- Authentication and security (MD5, SHA256, Base64)
- 7 example files demonstrating each endpoint
- Full documentation (README, DEVELOPMENT, EXAMPLES_GUIDE)
- 17 unit tests covering all modules
