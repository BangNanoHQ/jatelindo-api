// Transfer module for jatelindo-api

pub mod balance;
pub mod history;
pub mod inquiry;
pub mod login;
pub mod single_transfer;
pub mod status;

// Re-export commonly used types
pub use balance::{BalanceData, BalanceInquiryResponse};
pub use history::{TransactionHistoryData, TransactionHistoryRequest, TransactionHistoryResponse};
pub use inquiry::{InquiryInfo, InquiryRequest, InquiryResponse};
pub use login::{LoginData, LoginResponse};
pub use single_transfer::{
    DisbursementData, SingleTransferRequest, SingleTransferResponse, SourceAccount,
    DestinationAccount,
};
pub use status::{TransactionStatusData, TransactionStatusRequest, TransactionStatusResponse};
