use crate::types::{Status, TransactionType};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// Transaction history request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionHistoryRequest {
    #[serde(rename = "fromDate")]
    pub from_date: String, // Format: YYYY-MM-DD
    #[serde(rename = "toDate")]
    pub to_date: String, // Format: YYYY-MM-DD
}

impl TransactionHistoryRequest {
    pub fn new(from_date: String, to_date: String) -> Self {
        Self { from_date, to_date }
    }
}

/// Transaction history response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionHistoryResponse {
    #[serde(rename = "TransactionHistoryResponse")]
    pub transaction_history_response: Vec<TransactionHistoryData>,
    pub status: Status,
}

/// Transaction history data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionHistoryData {
    pub amount: String,
    #[serde(rename = "traceNumber")]
    pub trace_number: String,
    #[serde(rename = "transactionNumber")]
    pub transaction_number: String,
    #[serde(rename = "transactionDate")]
    pub transaction_date: DateTime<FixedOffset>,
    pub description: String,
    #[serde(rename = "transactionType")]
    pub transaction_type: TransactionType,
    #[serde(rename = "sourceAccount")]
    pub source_account: HistoryAccount,
    #[serde(rename = "destinationAccount")]
    pub destination_account: HistoryAccount,
}

/// Account information in transaction history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryAccount {
    pub name: String,
    pub username: String,
}

impl TransactionHistoryResponse {
    /// Check if the request was successful
    pub fn is_success(&self) -> bool {
        self.status.response_code == "A00"
    }

    /// Get all transactions
    pub fn transactions(&self) -> &[TransactionHistoryData] {
        &self.transaction_history_response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_history_response_deserialization() {
        let json = r#"{
            "TransactionHistoryResponse": [
                {
                    "amount": "-3500.00",
                    "traceNumber": "dc1d6b1d2efa28774d882338d8b9f3cd7dba8078106",
                    "transactionNumber": "2021071615472141100297075",
                    "transactionDate": "2021-07-16T15:47:21+07:00",
                    "description": "Disbursement Fee",
                    "transactionType": {
                        "name": "Disbursement"
                    },
                    "sourceAccount": {
                        "name": "Merchant JPA",
                        "username": "1112007"
                    },
                    "destinationAccount": {
                        "name": "Jatelindo",
                        "username": "jpa"
                    }
                }
            ],
            "status": {
                "responseCode": "A00",
                "message": "PROCESSED",
                "description": "Transaction completed"
            }
        }"#;

        let response: TransactionHistoryResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        assert_eq!(response.transactions().len(), 1);
    }
}
