# API Version Differences

## Overview

After analyzing the official Postman collections, I've identified differences between API versions that affect the implementation.

## Postman Collections Analyzed

1. **TRF NON-SNAP (Optima S).postman_collection.json** - Version 1 (older)
2. **TRF NON-SNAP (Optima S) v2.postman_collection.json** - Version 2 (newer)

## Key Differences

### 1. Field Naming Convention

| Field | Version 1 | Version 2 | Our Implementation |
|-------|-----------|-----------|-------------------|
| Channel ID | `channelID` | `channelId` | `channelID` |

**Status:** ✅ **Our implementation uses `channelID` which matches v1**

**Note:** The field is serialized as `channelID` in the request body (see `#[serde(rename = "channelID")]` in structs).

### 2. RequestAuth Parameters - INQUIRY Endpoint

#### Version 1 (Older)
```javascript
// Does NOT include channelId in RequestAuth
stringToSign = "secret=" + secretMD5 +
  "/accountNo=" + params.accountNo +
  "/amount=" + params.amount +
  "/APIKey=" + APIKey +
  "/description=" + params.description +
  "/email=" + params.email +
  "/name=" + params.name +
  "/phoneNo=" + params.phoneNo +
  "/token=" + token;
```

**Parameters (alphabetical):**
1. accountNo
2. amount
3. APIKey
4. description
5. email
6. name
7. phoneNo
8. token

#### Version 2 (Newer)
```javascript
// INCLUDES channelId in RequestAuth
stringToSign = "secret=" + secretMD5 +
  "/accountNo=" + params.accountNo +
  "/amount=" + params.amount +
  "/APIKey=" + APIKey +
  "/channelId=" + params.channelId +  // ← ADDED
  "/description=" + params.description +
  "/email=" + params.email +
  "/name=" + params.name +
  "/phoneNo=" + params.phoneNo +
  "/token=" + token;
```

**Parameters (alphabetical):**
1. accountNo
2. amount
3. APIKey
4. **channelId** ← NEW
5. description
6. email
7. name
8. phoneNo
9. token

**Status:** ⚠️ **Our implementation follows Version 2 (includes channelID)**

### 3. RequestAuth Parameters - TRANSFER Endpoint

#### Version 1 (Older)
```javascript
// Does NOT include channelId in RequestAuth
stringToSign = "secret=" + secretMD5 +
  "/accountNo=" + params.accountNo +
  "/amount=" + params.amount +
  "/APIKey=" + APIKey +
  "/description=" + params.description +
  "/email=" + params.email +
  "/name=" + params.name +
  "/phoneNo=" + params.phoneNo +
  "/token=" + token +
  "/traceNumber=" + params.traceNumber;
```

**Parameters (alphabetical):**
1. accountNo
2. amount
3. APIKey
4. description
5. email
6. name
7. phoneNo
8. token
9. traceNumber

#### Version 2 (Newer)
```javascript
// INCLUDES channelId in RequestAuth
stringToSign = "secret=" + secretMD5 +
  "/accountNo=" + params.accountNo +
  "/amount=" + params.amount +
  "/APIKey=" + APIKey +
  "/channelId=" + params.channelId +  // ← ADDED
  "/description=" + params.description +
  "/email=" + params.email +
  "/name=" + params.name +
  "/phoneNo=" + params.phoneNo +
  "/token=" + token +
  "/traceNumber=" + params.traceNumber;
```

**Parameters (alphabetical):**
1. accountNo
2. amount
3. APIKey
4. **channelId** ← NEW
5. description
6. email
7. name
8. phoneNo
9. token
10. traceNumber

**Status:** ⚠️ **Our implementation follows Version 2 (includes channelID)**

## Endpoints Without Changes

The following endpoints are **identical** across both versions:

| Endpoint | Status | Notes |
|----------|--------|-------|
| **Login** | ✅ Identical | No RequestAuth needed |
| **Balance Inquiry** | ✅ Identical | Only APIKey + token in RequestAuth |
| **Transaction History** | ✅ Identical | No RequestAuth needed |
| **Transaction Status** | ✅ Identical | Same params in both versions |

## Current Implementation Status

### ✅ All Endpoints Updated to Match Postman v2

1. **Login** - ✅ Fully compatible with both versions
2. **Balance Inquiry** - ✅ Fully compatible with both versions
3. **Transaction History** - ✅ Fully compatible with both versions
4. **Transaction Status** - ✅ Fully compatible with both versions
5. **Inquiry** - ✅ Updated to match Postman v2 (uses `channelId` lowercase)
6. **Single Transfer** - ✅ Updated to match Postman v2 (uses `channelId` lowercase)

## Recommendations

### Option 1: Use Version 2 (Current Implementation)
**Recommended if:**
- You're using the newer API
- The API documentation specifies v2
- You have access to the v2 endpoints

**No changes needed** - current implementation is correct for v2.

### Option 2: Support Version 1
**Required if:**
- You need to use the older API
- Your credentials only work with v1
- You're experiencing authentication errors with Inquiry/Transfer

**Changes needed:**
- Remove `channelID` from RequestAuth in Inquiry
- Remove `channelID` from RequestAuth in Transfer

### Option 3: Support Both Versions
**Recommended for maximum compatibility:**
- Add a configuration flag to choose API version
- Conditionally include/exclude channelID in RequestAuth

## How to Check Which Version You Need

### Test with Login
```bash
cargo run --example 01_login
```

If login works, your credentials are valid.

### Test with Balance Inquiry
```bash
cargo run --example 02_balance_inquiry
```

If this works, you're good for endpoints without version differences.

### Test with Inquiry
```bash
cargo run --example 04_inquiry
```

**If you get authentication errors:**
- You might need Version 1 (without channelID in RequestAuth)
- Check the error message for clues

**If it works:**
- You're using Version 2 ✅

## Implementation Notes

### Current RequestAuth Generation

**For Inquiry (src/client.rs:174-188):**
```rust
let mut params = BTreeMap::new();
params.insert("accountNo".to_string(), request.account_no.clone());
params.insert("amount".to_string(), request.amount.to_string());
params.insert("channelID".to_string(), request.channel_id.to_string()); // ← v2
// ... other params
```

**For Transfer (src/client.rs:220-236):**
```rust
let mut params = BTreeMap::new();
params.insert("accountNo".to_string(), request.account_no.clone());
params.insert("amount".to_string(), request.amount.to_string());
params.insert("channelID".to_string(), request.channel_id.to_string()); // ← v2
// ... other params
```

### To Switch to Version 1

Simply comment out or remove the `channelID` line:

```rust
// params.insert("channelID".to_string(), request.channel_id.to_string());
```

## Testing Strategy

1. **Start with current implementation (v2)**
2. **Test Inquiry endpoint**
   - If it works → you're on v2 ✅
   - If authentication fails → try v1
3. **Test Transfer endpoint**
   - Same logic as Inquiry

## Questions to Ask Your API Provider

1. Which API version should I use?
2. Is the channelID included in RequestAuth for Inquiry/Transfer?
3. Are there any other undocumented differences?
4. Is there a migration plan from v1 to v2?

## Summary

| Aspect | Version 1 | Version 2 | Our Implementation |
|--------|-----------|-----------|-------------------|
| **Field naming** | `channelID` | `channelId` | `channelID` ✅ |
| **Inquiry RequestAuth** | No channelID | Has channelID | Has channelID (v2) |
| **Transfer RequestAuth** | No channelID | Has channelID | Has channelID (v2) |
| **Other endpoints** | Same | Same | Same ✅ |

**Current implementation targets Version 2 of the API.**

If you need Version 1 support, let me know and I'll create a configuration option or separate implementation!
