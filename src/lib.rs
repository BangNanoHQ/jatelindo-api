// Core modules
pub mod auth;
pub mod channels;
pub mod client;
pub mod config;
pub mod error;
pub mod types;

// API endpoint modules
pub mod transfer;

// Re-export commonly used types for convenience
pub use auth::{Credentials, SessionToken};
pub use channels::{Channel, ChannelType, get_channels, get_bank_channels, get_ewallet_channels, get_channel_by_id, get_channel_by_alias};
pub use client::JatelindoClient;
pub use config::{Config, Environment};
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
