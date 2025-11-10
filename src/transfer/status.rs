use crate::types::Status;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// Transaction status request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatusRequest {
    #[serde(rename = "traceNumber")]
    pub trace_number: String,
}

impl TransactionStatusRequest {
    pub fn new(trace_number: String) -> Self {
        Self { trace_number }
    }
}

/// Transaction status response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatusResponse {
    #[serde(rename = "TransactionStatusResponse")]
    pub transaction_status_response: Vec<TransactionStatusData>,
    pub status: Status,
}

/// Transaction status data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatusData {
    #[serde(rename = "traceNumber")]
    pub trace_number: String,
    #[serde(rename = "transactionNumber")]
    pub transaction_number: String,
    #[serde(rename = "transactionState")]
    pub transaction_state: String,
    #[serde(rename = "transactionDate")]
    pub transaction_date: DateTime<FixedOffset>,
    pub description: String,
}

impl TransactionStatusResponse {
    /// Check if the request was successful
    pub fn is_success(&self) -> bool {
        self.status.response_code == "A00"
    }

    /// Get the transaction status data
    pub fn status_data(&self) -> Option<&TransactionStatusData> {
        self.transaction_status_response.first()
    }

    /// Check if the transaction is processed
    pub fn is_processed(&self) -> bool {
        self.status_data()
            .map(|data| data.transaction_state == "PROCESSED")
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_status_request() {
        let request = TransactionStatusRequest::new("20180410210912622396999".to_string());
        assert_eq!(request.trace_number, "20180410210912622396999");
    }

    #[test]
    fn test_transaction_status_response_deserialization() {
        let json = r#"{
            "TransactionStatusResponse": [
                {
                    "traceNumber": "201804102109126221260",
                    "transactionNumber": "2021110222552316200330941",
                    "transactionState": "PROCESSED",
                    "transactionDate": "2021-11-02T22:55:23+07:00",
                    "description": "Account No : 140397 - UAT"
                }
            ],
            "status": {
                "responseCode": "A00",
                "message": "PROCESSED",
                "description": "Transaction completed"
            }
        }"#;

        let response: TransactionStatusResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        assert!(response.is_processed());
    }
}
