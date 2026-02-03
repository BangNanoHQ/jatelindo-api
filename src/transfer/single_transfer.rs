use crate::types::{Status, TransactionType};
use serde::{Deserialize, Serialize};

/// Single transfer request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleTransferRequest {
    #[serde(rename = "accountNo")]
    pub account_no: String,
    #[serde(rename = "traceNumber")]
    pub trace_number: String,
    pub amount: u64,
    #[serde(rename = "channelId")]
    pub channel_id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "phoneNo")]
    pub phone_no: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl SingleTransferRequest {
    /// Create a new single transfer request
    pub fn new(
        account_no: String,
        trace_number: String,
        amount: u64,
        channel_id: u32,
        phone_no: String,
        name: String,
    ) -> Self {
        Self {
            account_no,
            trace_number,
            amount,
            channel_id,
            description: None,
            phone_no,
            name,
            email: None,
        }
    }

    /// Set optional description
    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Set optional email
    pub fn with_email(mut self, email: String) -> Self {
        self.email = Some(email);
        self
    }
}

/// Single transfer response (Disbursement response)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleTransferResponse {
    #[serde(rename = "DisbursementResponse")]
    pub disbursement_response: Option<Vec<DisbursementData>>,
    #[serde(rename = "traceNumber")]
    pub trace_number: Option<String>,
    pub status: Status,
}

/// Disbursement data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisbursementData {
    #[serde(rename = "transactionType")]
    pub transaction_type: TransactionType,
    #[serde(rename = "traceNumber")]
    pub trace_number: String,
    #[serde(rename = "transactionNumber")]
    pub transaction_number: String,
    #[serde(rename = "sourceAccount")]
    pub source_account: SourceAccount,
    #[serde(rename = "destinationAccount")]
    pub destination_account: DestinationAccount,
    #[serde(rename = "customerAdmin", skip_serializing_if = "Option::is_none")]
    pub customer_admin: Option<String>,
}

/// Source account information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceAccount {
    #[serde(rename = "fromName")]
    pub from_name: String,
    #[serde(rename = "fromUsername")]
    pub from_username: String,
}

/// Destination account information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DestinationAccount {
    #[serde(rename = "accountNo")]
    pub account_no: String,
    #[serde(rename = "bankName")]
    pub bank_name: String,
}

impl SingleTransferResponse {
    /// Check if the transfer was successful or requested
    pub fn is_success(&self) -> bool {
        matches!(
            self.status.response_code.as_str(),
            "A00" | "A01"
        )
    }

    /// Check if the transfer needs status check
    pub fn needs_status_check(&self) -> bool {
        self.status.response_code == "A01"
    }

    /// Get the disbursement data
    pub fn disbursement_data(&self) -> Option<&DisbursementData> {
        self.disbursement_response.as_ref()?.first()
    }
    
    /// Get the trace number
    pub fn trace_number(&self) -> Option<String> {
        // trace number or empty
        self.trace_number.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_transfer_request_builder() {
        let request = SingleTransferRequest::new(
            "701075323".to_string(),
            "201804102109126221250".to_string(),
            35111,
            2,
            "08118503483".to_string(),
            "Fikri Ilyas".to_string(),
        )
        .with_description("testing".to_string())
        .with_email("fikri@email.com".to_string());

        assert_eq!(request.account_no, "701075323");
        assert_eq!(request.trace_number, "201804102109126221250");
        assert_eq!(request.amount, 35111);
    }

    #[test]
    fn test_single_transfer_response_deserialization() {
        let json = r#"{
            "DisbursementResponse": [
                {
                    "transactionType": {
                        "name": "Disbursement"
                    },
                    "traceNumber": "201804102109126221666",
                    "transactionNumber": "2022032123591163900596096",
                    "sourceAccount": {
                        "fromName": "Merchant JPA",
                        "fromUsername": "1112007"
                    },
                    "destinationAccount": {
                        "accountNo": "701075323",
                        "bankName": "Bank Permata"
                    },
                    "customerAdmin": "6500"
                }
            ],
            "status": {
                "responseCode": "A01",
                "message": "REQUESTED",
                "description": "Transaction received"
            }
        }"#;

        let response: SingleTransferResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        assert!(response.needs_status_check());
    }
}
