// Core modules
pub mod auth;
pub mod client;
pub mod config;
pub mod error;
pub mod types;

// API endpoint modules
pub mod transfer;

// Re-export commonly used types for convenience
pub use auth::{Credentials, SessionToken};
pub use client::JatelindoClient;
pub use config::Config;
pub use error::{JatelindoError, Result};
pub use types::{ResponseCode, Status};

// Re-export transfer module types
pub use transfer::{
    BalanceData, BalanceInquiryResponse, DisbursementData, InquiryInfo, InquiryRequest,
    InquiryResponse, LoginData, LoginResponse, SingleTransferRequest, SingleTransferResponse,
    TransactionHistoryData, TransactionHistoryRequest, TransactionHistoryResponse,
    TransactionStatusData, TransactionStatusRequest, TransactionStatusResponse,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
