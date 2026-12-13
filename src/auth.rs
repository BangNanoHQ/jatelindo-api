use crate::error::Result;
use base64::{engine::general_purpose, Engine as _};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Credentials for API authentication
#[derive(Clone)]
pub struct Credentials {
    /// API Key provided by JPA
    pub api_key: String,
    /// Username provided by JPA
    pub username: String,
    /// Password provided by JPA
    pub password: String,
    /// Secret key provided by JPA (will be MD5 hashed)
    pub secret: String,
}

/// Never the values: whatever logs a client with {:?} must not log these.
impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Credentials(..)")
    }
}

impl Credentials {
    /// Create new credentials
    pub fn new(api_key: String, username: String, password: String, secret: String) -> Self {
        Self {
            api_key,
            username,
            password,
            secret,
        }
    }

    /// Generate Basic Auth header value (base64 encoded username:password)
    pub fn basic_auth(&self) -> String {
        let auth_string = format!("{}:{}", self.username, self.password);
        general_purpose::STANDARD.encode(auth_string.as_bytes())
    }

    /// Generate MD5 hash of the secret
    pub fn hashed_secret(&self) -> String {
        let digest = md5::compute(self.secret.as_bytes());
        format!("{:x}", digest)
    }
}

/// Generate RequestAuth header value using SHA256
/// 
/// Format: SHA256(secret=[HASHED_SECRET]/[PARAM_1]=[VALUE_1]/[PARAM_2]=[VALUE_2]/...)
/// Parameters must be in case-insensitive alphabetical order
pub fn generate_request_auth(
    hashed_secret: &str,
    params: &BTreeMap<String, String>,
) -> Result<String> {
    // Sort parameters by case-insensitive alphabetical order
    let mut sorted_params: Vec<(&String, &String)> = params.iter().collect();
    sorted_params.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    
    // Build the string to hash
    let mut auth_string = format!("secret={}", hashed_secret);
    
    for (key, value) in sorted_params {
        auth_string.push_str(&format!("/{}={}", key, value));
    }

    // Generate SHA256 hash
    let mut hasher = Sha256::new();
    hasher.update(auth_string.as_bytes());
    let result = hasher.finalize();
    
    Ok(format!("{:x}", result))
}

/// Session token holder
#[derive(Debug, Clone)]
pub struct SessionToken {
    pub token: String,
}

impl SessionToken {
    pub fn new(token: String) -> Self {
        Self { token }
    }

    /// Get Bearer token format for Authorization header
    pub fn bearer_token(&self) -> String {
        format!("Bearer {}", self.token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_auth() {
        let creds = Credentials::new(
            "test_api_key".to_string(),
            "1112143".to_string(),
            "123456".to_string(),
            "test_secret".to_string(),
        );
        
        let basic_auth = creds.basic_auth();
        assert_eq!(basic_auth, "MTExMjE0MzoxMjM0NTY=");
    }

    #[test]
    fn test_md5_hash() {
        let creds = Credentials::new(
            "test_api_key".to_string(),
            "username".to_string(),
            "password".to_string(),
            "65e9c860-611c-11ea-beb5-02425f43d8aa".to_string(),
        );
        
        let hashed = creds.hashed_secret();
        assert_eq!(hashed, "325f1d2c121f007547fcabaafcea1749");
    }

    #[test]
    fn test_request_auth_generation() {
        // Test with the exact example from the documentation
        let hashed_secret = "caa022e1fddf372d728e317a42f264db";
        let mut params = BTreeMap::new();
        params.insert("amount".to_string(), "43000".to_string());
        params.insert("description".to_string(), "IPLRT003".to_string());
        params.insert("fullpayment".to_string(), "false".to_string());
        params.insert("name".to_string(), "Arie".to_string());
        params.insert("referenceNumber".to_string(), "12345678".to_string());
        params.insert("persistent".to_string(), "true".to_string());
        params.insert("token".to_string(), "eyJhbGciOiJIUzI1NiJ9.eyJzdWliOiJBdXRob3JpemF0aW9uliwiaXNzIjoiSIBBliwiZXhwIjoxNTU2MDkxNzczLCJqdGkiOiIxMTEyMTQzIn0.AsrpFzm0-34yvC0BNCJGg-J57ziVA5fAHn7f8_X7aAw".to_string());
        
        // Build the string to see what we're hashing
        let mut auth_string = format!("secret={}", hashed_secret);
        for (key, value) in params.iter() {
            auth_string.push_str(&format!("/{}={}", key, value));
        }
        println!("Auth string: {}", auth_string);
        
        let request_auth = generate_request_auth(hashed_secret, &params).unwrap();
        println!("Generated hash: {}", request_auth);
        
        // Expected result from documentation
        println!("Expected hash:  6c5c8232f4777a96ebc9961e61b5893be7ab30b9c736ae095365974d884ec108");
        assert_eq!(request_auth, "6c5c8232f4777a96ebc9961e61b5893be7ab30b9c736ae095365974d884ec108");
    }
}
