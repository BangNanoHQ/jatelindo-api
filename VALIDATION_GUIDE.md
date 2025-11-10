# Validation Guide - Testing Your Credentials

## 🎯 What You Need to Know

### The Email is Confusing - Here's What Matters

The email mentions **"Bit 18, Bit 32, Bit 41, Bit 42"** - **IGNORE THESE!**

These are ISO 8583 fields for core banking socket connections. You're using the **REST API**, which is completely different and much simpler.

## ✅ What You Actually Have

### 1. API Credentials (Development)
```
URL:      https://dev-transferonline.fello.id:14890
Username: devids
Password: dlijlk125
API Key:  534715a1-348e-11ee-80e3-00259064666c
Secret:   uihjbmn1281AS8sh1
```

### 2. Test Account Numbers
| Bank | Account Number | Purpose | Channel ID |
|------|---------------|---------|------------|
| Mandiri | `1250010399080` | ✅ Valid test account | 3 |
| BCA | `7890654041` | ✅ Valid test account | 4 |
| BNI | `0449544599` | ✅ Valid test account | 5 |
| Mandiri | `1250010399081` | ❌ Invalid (for error testing) | 3 |

### 3. Test Limits (BCA Account)
- **Below minimum**: < IDR 5,000 (should fail)
- **Above maximum**: > IDR 150,000,000 (should fail)
- **Valid range**: IDR 5,000 - 150,000,000

## 🚀 How to Validate

### Step 1: Run the Validation Script

```bash
cargo run --example 00_validate_credentials
```

This will test:
1. ✅ Login with your credentials
2. ✅ Balance inquiry
3. ✅ Transaction history
4. ✅ Valid account inquiry (Mandiri)
5. ✅ Valid account inquiry (BCA)
6. ✅ Invalid account inquiry (should fail)
7. ✅ Below-limit amount (should fail)

### Step 2: Expected Results

#### ✅ Success Scenario
```
Test 1: LOGIN
✅ LOGIN SUCCESSFUL
   Token: eyJhbGciOiJIUzI1NiJ9...
   Status: A00 - PROCESSED

Test 2: BALANCE INQUIRY
✅ BALANCE INQUIRY SUCCESSFUL
   Account: Merchant JPA
   Balance: Rp.18.494.716,00
   Reserved: Rp.-1.532.555,00

Test 3: TRANSACTION HISTORY
✅ TRANSACTION HISTORY SUCCESSFUL
   Found 5 transaction(s)

Test 4: INQUIRY - Valid Mandiri Account
✅ INQUIRY SUCCESSFUL
   Account Holder: [Name from bank]
   Bank: BANK MANDIRI
   Account Number: 1250010399080
   Admin Fee: IDR 6500

Test 5: INQUIRY - Valid BCA Account
✅ INQUIRY SUCCESSFUL
   Account Holder: [Name from bank]
   Bank: BANK CENTRAL ASIA
   Account Number: 7890654041
   Admin Fee: IDR 6500

Test 6: INQUIRY - Invalid Account
✅ EXPECTED FAILURE: S14 - INVALID_ACCOUNT
   This is correct - invalid accounts should fail

Test 7: INQUIRY - Below Minimum Amount
✅ EXPECTED FAILURE: T16 - AMOUNT_BELOW_LIMIT
   This is correct - amounts below 5,000 should fail
```

#### ❌ Common Failures

**Login Failed:**
```
❌ LOGIN FAILED: HTTP error: Connection refused
```
**Solution:** Your IP needs to be whitelisted by Jatelindo. Contact them.

**Inquiry Failed with Auth Error:**
```
❌ INQUIRY FAILED: A90 - UNAUTHORIZED_ACCESS
```
**Solution:** RequestAuth hash mismatch. This shouldn't happen with the updated code.

**Inquiry Failed - Account Not Found:**
```
❌ INQUIRY FAILED: S14 - INVALID_ACCOUNT
```
**Solution:** Test account might be inactive. Try other test accounts.

## 🔍 Understanding the Email

### What the Email Actually Means

The email from Yudha mentions:
- **Bit 18 = 6021**: Merchant category code (for ISO 8583)
- **Bit 32 = 008**: Acquiring institution code
- **Bit 41 = DEVLUKPB**: Terminal ID
- **Bit 42 = 200900100800000**: Merchant ID

**These are NOT used in the REST API!** They're for a different integration method (socket-based ISO 8583 messaging).

### What You Actually Need

For the REST API (which you're using), you only need:
1. ✅ URL: `https://dev-transferonline.fello.id:14890`
2. ✅ Username: `devids`
3. ✅ Password: `dlijlk125`
4. ✅ API Key: `534715a1-348e-11ee-80e3-00259064666c`
5. ✅ Secret: `uihjbmn1281AS8sh1`

Everything else in the email is for a different integration type.

## 📋 Validation Checklist

Before deploying to production:

- [ ] Login works with development credentials
- [ ] Balance inquiry returns data
- [ ] Transaction history works
- [ ] Valid account inquiry succeeds (Mandiri)
- [ ] Valid account inquiry succeeds (BCA)
- [ ] Invalid account inquiry fails correctly
- [ ] Below-limit amount fails correctly
- [ ] Your IP is whitelisted with Jatelindo

## 🎯 Next Steps After Validation

### If All Tests Pass ✅

1. **Test a small transfer** (use example `05_single_transfer.rs`)
   - Use a small amount (e.g., IDR 10,000)
   - Use one of the valid test accounts
   - Verify the transfer completes

2. **Check transaction status** (use example `06_transaction_status.rs`)
   - Use the trace number from your transfer
   - Verify status checking works

3. **Request production credentials**
   - Contact Jatelindo for production URL and credentials
   - Update your code to use production environment

### If Tests Fail ❌

1. **Login fails:**
   - Contact Jatelindo to whitelist your IP
   - Verify you can access `https://dev-transferonline.fello.id:14890`
   - Check firewall settings

2. **Inquiry fails with auth error:**
   - Double-check credentials match exactly
   - Verify the implementation matches Postman v2
   - Check if API version changed

3. **Test accounts don't work:**
   - Ask Jatelindo if test accounts are still active
   - Request new test account numbers
   - Try different channel IDs

## 🔐 Security Notes

1. **Never commit credentials** to version control
2. **Use environment variables** in production
3. **Rotate credentials** regularly
4. **Keep the secret** truly secret
5. **Monitor API usage** for anomalies

## 📞 Support

If you encounter issues:

1. **Check the error code** in the response
2. **Review the API documentation** (`docs/TRANSFER_API.md`)
3. **Contact Jatelindo support** (Yudha Rama Putra)
4. **Provide specific error messages** when asking for help

## 🎉 Success Criteria

Your implementation is validated when:

✅ All 7 tests in the validation script pass
✅ You can perform a test transfer successfully
✅ Transaction status checking works
✅ Error cases are handled correctly

Once validated, you're ready for production! 🚀
