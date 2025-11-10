use crate::types::{Account, Member, Status};
use serde::{Deserialize, Serialize};

/// Balance inquiry response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceInquiryResponse {
    #[serde(rename = "BalanceInquiryResponse")]
    pub balance_inquiry_response: Vec<BalanceData>,
    pub status: Status,
}

/// Balance data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceData {
    #[serde(rename = "accountBalance")]
    pub account_balance: String,
    #[serde(rename = "reservedAmount")]
    pub reserved_amount: String,
    pub member: Member,
    pub account: Account,
}

impl BalanceInquiryResponse {
    /// Check if the inquiry was successful
    pub fn is_success(&self) -> bool {
        self.status.response_code == "A00"
    }

    /// Get the balance data
    pub fn balance_data(&self) -> Option<&BalanceData> {
        self.balance_inquiry_response.first()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_balance_response_deserialization() {
        let json = r#"{
            "BalanceInquiryResponse": [
                {
                    "accountBalance": "Rp.18.494.716,00",
                    "reservedAmount": "Rp.-1.532.555,00",
                    "member": {
                        "name": "Merchant JPA",
                        "username": "1112007"
                    },
                    "account": {
                        "name": "Rekening Pooling Partner",
                        "id": "3"
                    }
                }
            ],
            "status": {
                "responseCode": "A00",
                "message": "PROCESSED",
                "description": "Transaction completed"
            }
        }"#;

        let response: BalanceInquiryResponse = serde_json::from_str(json).unwrap();
        assert!(response.is_success());
        let balance = response.balance_data().unwrap();
        assert_eq!(balance.account_balance, "Rp.18.494.716,00");
    }
}
