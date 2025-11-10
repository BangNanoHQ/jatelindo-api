use crate::types::Status;
use serde::{Deserialize, Serialize};

/// Login response containing the session token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    #[serde(rename = "LoginResponse")]
    pub login_response: Vec<LoginData>,
    pub status: Status,
}

/// Login data containing the token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginData {
    pub token: String,
}

impl LoginResponse {
    /// Extract the token from the response
    pub fn token(&self) -> Option<String> {
        self.login_response.first().map(|data| data.token.clone())
    }

    /// Check if login was successful
    pub fn is_success(&self) -> bool {
        self.status.response_code == "A00"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_login_response_deserialization() {
        let json = r#"{
            "LoginResponse": [
                {
                    "token": "eyJhbGciOiJIUzI1NiJ9.test"
                }
            ],
            "status": {
                "responseCode": "A00",
                "message": "PROCESSED",
                "description": "Transaction completed"
            }
        }"#;

        let response: LoginResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        assert_eq!(response.token().unwrap(), "eyJhbGciOiJIUzI1NiJ9.test");
    }
}
