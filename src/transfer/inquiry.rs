use crate::types::Status;
use serde::{Deserialize, Serialize};

/// Inquiry request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InquiryRequest {
    #[serde(rename = "accountNo")]
    pub account_no: String,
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

impl InquiryRequest {
    /// Create a new inquiry request
    pub fn new(
        account_no: String,
        amount: u64,
        channel_id: u32,
        phone_no: String,
        name: String,
    ) -> Self {
        Self {
            account_no,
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

/// Inquiry response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InquiryResponse {
    #[serde(rename = "inquiryInfo", skip_serializing_if = "Option::is_none")]
    pub inquiry_info: Option<InquiryInfo>,
    #[serde(rename = "referenceID", skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    pub status: Status,
}

/// Inquiry information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InquiryInfo {
    #[serde(rename = "accountName")]
    pub account_name: String,
    #[serde(rename = "accountNo")]
    pub account_no: String,
    #[serde(rename = "bankName")]
    pub bank_name: String,
    #[serde(rename = "customerAdmin", skip_serializing_if = "Option::is_none")]
    pub customer_admin: Option<String>,
}

impl InquiryResponse {
    /// Check if the inquiry was successful
    pub fn is_success(&self) -> bool {
        self.status.response_code == "A00"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inquiry_request_builder() {
        let request = InquiryRequest::new(
            "5230258581".to_string(),
            10000,
            4,
            "08118503483".to_string(),
            "Fikri Ilyas".to_string(),
        )
        .with_description("testing PAT".to_string())
        .with_email("fikri@email.com".to_string());

        assert_eq!(request.account_no, "5230258581");
        assert_eq!(request.amount, 10000);
        assert_eq!(request.channel_id, 4);
        assert_eq!(request.description.unwrap(), "testing PAT");
        assert_eq!(request.email.unwrap(), "fikri@email.com");
    }

    #[test]
    fn test_inquiry_response_deserialization() {
        let json = r#"{
            "inquiryInfo": {
                "accountName": "CATUR NUGROHO",
                "accountNo": "140397",
                "bankName": "BANK CENTRAL ASIA",
                "customerAdmin": "6500"
            },
            "referenceID": "122a8810-a939-11ec-89ec-024290aa468c",
            "status": {
                "responseCode": "A00",
                "message": "PROCESSED",
                "description": "Transaction completed"
            }
        }"#;

        let response: InquiryResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        assert_eq!(response.inquiry_info.unwrap().account_name, "CATUR NUGROHO");
    }
}
