use serde::{Deserialize, Serialize};
use std::fmt;

/// API response status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    #[serde(rename = "responseCode")]
    pub response_code: String,
    pub message: String,
    pub description: String,
}

impl Status {
    /// Get the response code as an enum
    pub fn code(&self) -> ResponseCode {
        ResponseCode::from_code(&self.response_code)
    }

    /// Check if the response indicates success
    pub fn is_success(&self) -> bool {
        matches!(self.code(), ResponseCode::Processed)
    }

    /// Check if the response indicates the transaction needs status checking
    pub fn needs_status_check(&self) -> bool {
        self.code().needs_status_check()
    }

    /// Check if the response indicates an error
    pub fn is_error(&self) -> bool {
        !matches!(
            self.code(),
            ResponseCode::Processed | ResponseCode::Requested
        )
    }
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
    /// A00 - PROCESSED: Transaction completed successfully
    Processed,
    /// A01 - REQUESTED: Transaction received (needs status check)
    Requested,
    /// P16 - DUPLICATE_TRANSACTION: Duplicate transaction entry
    DuplicateTransaction,
    /// T40 - TRANSACTION_FAILED: Transaction failed
    TransactionFailed,
    /// T40 - TRANSACTION_BLOCKED: Blocked by bank, too many requests
    TransactionBlocked,
    /// S14 - INACTIVE_ACCOUNT: Account is inactive
    InactiveAccount,
    /// S14 - INVALID_ACCOUNT: Account number not found
    InvalidAccount,
    /// T18 - TRANSACTION_AMOUNT_ABOVE_LIMIT: Amount exceeds maximum
    AmountAboveLimit,
    /// T16 - TRANSACTION_AMOUNT_BELOW_LIMIT: Amount below minimum
    AmountBelowLimit,
    /// T40 - TRANSACTION_REJECTED: Transaction rejected by destination bank
    TransactionRejected,
    /// D14 - INVALID_DESTINATION: Invalid channel ID
    InvalidDestination,
    /// E99 - UNKNOWN_ERROR: Unknown error (needs status check)
    UnknownError,
    /// E18 - TIMEOUT: Request timed out (needs status check)
    Timeout,
    /// A90 - UNAUTHORIZED_ACCESS: Authorization failed
    UnauthorizedAccess,
    /// S84 - NO_TRANSACTION: No transaction found
    NoTransaction,
    /// Other/unknown response code
    Other(String),
}

impl ResponseCode {
    /// Parse a response code string into the enum
    pub fn from_code(code: &str) -> Self {
        match code {
            "A00" => Self::Processed,
            "A01" => Self::Requested,
            "P16" => Self::DuplicateTransaction,
            "T40" => Self::TransactionFailed,
            "S14" => Self::InactiveAccount,
            "T18" => Self::AmountAboveLimit,
            "T16" => Self::AmountBelowLimit,
            "D14" => Self::InvalidDestination,
            "E99" => Self::UnknownError,
            "E18" => Self::Timeout,
            "A90" => Self::UnauthorizedAccess,
            "S84" => Self::NoTransaction,
            _ => Self::Other(code.to_string()),
        }
    }

    /// Convert the enum back to the response code string
    pub fn to_code(&self) -> String {
        match self {
            Self::Processed => "A00".to_string(),
            Self::Requested => "A01".to_string(),
            Self::DuplicateTransaction => "P16".to_string(),
            Self::TransactionFailed => "T40".to_string(),
            Self::TransactionBlocked => "T40".to_string(),
            Self::InactiveAccount => "S14".to_string(),
            Self::InvalidAccount => "S14".to_string(),
            Self::AmountAboveLimit => "T18".to_string(),
            Self::AmountBelowLimit => "T16".to_string(),
            Self::TransactionRejected => "T40".to_string(),
            Self::InvalidDestination => "D14".to_string(),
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

    /// Check if this response code indicates success
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Processed)
    }

    /// Check if this response code indicates an error
    pub fn is_error(&self) -> bool {
        !matches!(self, Self::Processed | Self::Requested)
    }

    /// Get a human-readable description of the response code
    pub fn description(&self) -> &str {
        match self {
            Self::Processed => "Transaction completed successfully",
            Self::Requested => "Transaction received and being processed",
            Self::DuplicateTransaction => "Duplicate transaction detected",
            Self::TransactionFailed => "Transaction failed",
            Self::TransactionBlocked => "Transaction blocked by bank",
            Self::InactiveAccount => "Account is inactive",
            Self::InvalidAccount => "Account number not found",
            Self::AmountAboveLimit => "Amount exceeds maximum limit",
            Self::AmountBelowLimit => "Amount below minimum limit",
            Self::TransactionRejected => "Transaction rejected by destination bank",
            Self::InvalidDestination => "Invalid destination/channel ID",
            Self::UnknownError => "Unknown error occurred",
            Self::Timeout => "Request timed out",
            Self::UnauthorizedAccess => "Authorization failed",
            Self::NoTransaction => "No transaction found",
            Self::Other(_) => "Unknown response code",
        }
    }
}

impl fmt::Display for ResponseCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", self.to_code(), self.description())
    }
}
