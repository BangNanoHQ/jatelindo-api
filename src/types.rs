use serde::{Deserialize, Serialize};

/// API response status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    #[serde(rename = "responseCode")]
    pub response_code: String,
    pub message: String,
    pub description: String,
}

/// Channel information for transfers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: u32,
    pub name: String,
}

/// Account information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// Member information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    pub username: String,
}

/// Transaction type information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionType {
    pub name: String,
}

/// Response code enum for common response codes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseCode {
    /// A00 - Transaction completed successfully
    Processed,
    /// A01 - Transaction received
    Requested,
    /// P16 - Duplicate transaction
    DuplicateTransaction,
    /// T40 - Transaction failed
    TransactionFailed,
    /// T40 - Transaction blocked
    TransactionBlocked,
    /// S14 - Inactive account
    InactiveAccount,
    /// T18 - Amount above limit
    AmountAboveLimit,
    /// T16 - Amount below limit
    AmountBelowLimit,
    /// T40 - Transaction rejected
    TransactionRejected,
    /// S14 - Invalid account
    InvalidAccount,
    /// E99 - Unknown error
    UnknownError,
    /// E18 - Timeout
    Timeout,
    /// A90 - Unauthorized access
    UnauthorizedAccess,
    /// S84 - No transaction found
    NoTransaction,
    /// Other response code
    Other(String),
}

impl ResponseCode {
    pub fn from_code(code: &str) -> Self {
        match code {
            "A00" => Self::Processed,
            "A01" => Self::Requested,
            "P16" => Self::DuplicateTransaction,
            "T40" => Self::TransactionFailed,
            "S14" => Self::InactiveAccount,
            "T18" => Self::AmountAboveLimit,
            "T16" => Self::AmountBelowLimit,
            "E99" => Self::UnknownError,
            "E18" => Self::Timeout,
            "A90" => Self::UnauthorizedAccess,
            "S84" => Self::NoTransaction,
            _ => Self::Other(code.to_string()),
        }
    }

    pub fn to_code(&self) -> String {
        match self {
            Self::Processed => "A00".to_string(),
            Self::Requested => "A01".to_string(),
            Self::DuplicateTransaction => "P16".to_string(),
            Self::TransactionFailed => "T40".to_string(),
            Self::TransactionBlocked => "T40".to_string(),
            Self::InactiveAccount => "S14".to_string(),
            Self::AmountAboveLimit => "T18".to_string(),
            Self::AmountBelowLimit => "T16".to_string(),
            Self::TransactionRejected => "T40".to_string(),
            Self::InvalidAccount => "S14".to_string(),
            Self::UnknownError => "E99".to_string(),
            Self::Timeout => "E18".to_string(),
            Self::UnauthorizedAccess => "A90".to_string(),
            Self::NoTransaction => "S84".to_string(),
            Self::Other(code) => code.clone(),
        }
    }

    /// Check if this response code requires checking transaction status
    pub fn needs_status_check(&self) -> bool {
        matches!(
            self,
            Self::Requested | Self::UnknownError | Self::Timeout
        )
    }
}
