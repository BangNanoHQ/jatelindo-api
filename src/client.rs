use crate::auth::{generate_request_auth, Credentials, SessionToken};
use crate::config::{endpoints, Config};
use crate::error::{JatelindoError, Result};
use crate::transfer::*;
use reqwest::Client as HttpClient;
use std::collections::BTreeMap;
use std::time::Duration;

/// Main client for interacting with the Jatelindo Transfer API
#[derive(Debug, Clone)]
pub struct JatelindoClient {
    config: Config,
    credentials: Credentials,
    http_client: HttpClient,
    session_token: Option<SessionToken>,
}

impl JatelindoClient {
    /// Create a new Jatelindo API client
    pub fn new(config: Config, credentials: Credentials) -> Result<Self> {
        let http_client = HttpClient::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| JatelindoError::ConfigError(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self {
            config,
            credentials,
            http_client,
            session_token: None,
        })
    }

    /// Create a client for development environment
    /// Note: Accepts invalid SSL certificates for development servers
    pub fn development(credentials: Credentials) -> Result<Self> {
        let config = Config::development()?;
        
        // Development client accepts invalid certificates (self-signed, etc.)
        let http_client = HttpClient::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| JatelindoError::ConfigError(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self {
            config,
            credentials,
            http_client,
            session_token: None,
        })
    }

    /// Create a client for production environment
    pub fn production(credentials: Credentials) -> Result<Self> {
        let config = Config::production()?;
        Self::new(config, credentials)
    }

    /// Get the current session token
    pub fn session_token(&self) -> Option<&SessionToken> {
        self.session_token.as_ref()
    }

    /// Set the session token manually
    pub fn set_session_token(&mut self, token: SessionToken) {
        self.session_token = Some(token);
    }

    /// Login to get a session token
    pub async fn login(&mut self) -> Result<LoginResponse> {
        let url = self.config.endpoint(endpoints::LOGIN)?;

        let response = self
            .http_client
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("APIKey", &self.credentials.api_key)
            .header(
                "Authorization",
                format!("Basic {}", self.credentials.basic_auth()),
            )
            .send()
            .await?;

        let login_response: LoginResponse = response.json().await?;

        // Check if login was successful
        if !login_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: login_response.status.response_code.clone(),
                message: login_response.status.message.clone(),
                description: login_response.status.description.clone(),
            });
        }

        // Store the session token
        if let Some(token) = login_response.token() {
            self.session_token = Some(SessionToken::new(token));
        }

        Ok(login_response)
    }

    /// Helper to generate RequestAuth header
    fn generate_request_auth(&self, params: &BTreeMap<String, String>) -> Result<String> {
        let hashed_secret = self.credentials.hashed_secret();
        generate_request_auth(&hashed_secret, params)
    }

    /// Helper to ensure we have a valid session token
    fn ensure_authenticated(&self) -> Result<&SessionToken> {
        self.session_token
            .as_ref()
            .ok_or_else(|| JatelindoError::AuthenticationError("Not logged in. Call login() first.".to_string()))
    }

    /// Balance inquiry - check account balance
    pub async fn balance_inquiry(&self) -> Result<BalanceInquiryResponse> {
        let token = self.ensure_authenticated()?;
        let url = self.config.endpoint(endpoints::BALANCE_INQUIRY)?;

        // Generate RequestAuth with token parameter
        let mut params = BTreeMap::new();
        params.insert("token".to_string(), token.token.clone());
        let request_auth = self.generate_request_auth(&params)?;

        let response = self
            .http_client
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("APIKey", &self.credentials.api_key)
            .header("RequestAuth", request_auth)
            .header("Authorization", token.bearer_token())
            .send()
            .await?;

        let balance_response: BalanceInquiryResponse = response.json().await?;

        if !balance_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: balance_response.status.response_code.clone(),
                message: balance_response.status.message.clone(),
                description: balance_response.status.description.clone(),
            });
        }

        Ok(balance_response)
    }

    /// Transaction history - get transaction history for a date range
    pub async fn transaction_history(
        &self,
        request: TransactionHistoryRequest,
    ) -> Result<TransactionHistoryResponse> {
        let token = self.ensure_authenticated()?;
        let url = self.config.endpoint(endpoints::TRANSACTION_HISTORY)?;

        let response = self
            .http_client
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("APIKey", &self.credentials.api_key)
            .header("Authorization", token.bearer_token())
            .form(&request)
            .send()
            .await?;

        let history_response: TransactionHistoryResponse = response.json().await?;

        if !history_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: history_response.status.response_code.clone(),
                message: history_response.status.message.clone(),
                description: history_response.status.description.clone(),
            });
        }

        Ok(history_response)
    }

    /// Inquiry - check destination account before transfer
    pub async fn inquiry(&self, request: InquiryRequest) -> Result<InquiryResponse> {
        let token = self.ensure_authenticated()?;
        let url = self.config.endpoint(endpoints::INQUIRY)?;

        // Build params for RequestAuth (alphabetically ordered)
        let mut params = BTreeMap::new();
        params.insert("accountNo".to_string(), request.account_no.clone());
        params.insert("amount".to_string(), request.amount.to_string());
        params.insert("channelId".to_string(), request.channel_id.to_string());
        if let Some(desc) = &request.description {
            params.insert("description".to_string(), desc.clone());
        }
        if let Some(email) = &request.email {
            params.insert("email".to_string(), email.clone());
        }
        params.insert("name".to_string(), request.name.clone());
        params.insert("phoneNo".to_string(), request.phone_no.clone());
        params.insert("token".to_string(), token.token.clone());

        let request_auth = self.generate_request_auth(&params)?;

        let response = self
            .http_client
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("APIKey", &self.credentials.api_key)
            .header("RequestAuth", request_auth)
            .header("Authorization", token.bearer_token())
            .form(&request)
            .send()
            .await?;

        let inquiry_response: InquiryResponse = response.json().await?;

        if !inquiry_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: inquiry_response.status.response_code.clone(),
                message: inquiry_response.status.message.clone(),
                description: inquiry_response.status.description.clone(),
            });
        }

        Ok(inquiry_response)
    }

    /// Single transfer - execute a transfer to a single destination
    pub async fn single_transfer(
        &self,
        request: SingleTransferRequest,
    ) -> Result<SingleTransferResponse> {
        let token = self.ensure_authenticated()?;
        let url = self.config.endpoint(endpoints::SINGLE_TRANSFER)?;

        // Build params for RequestAuth (alphabetically ordered)
        let mut params = BTreeMap::new();
        params.insert("accountNo".to_string(), request.account_no.clone());
        params.insert("amount".to_string(), request.amount.to_string());
        params.insert("channelId".to_string(), request.channel_id.to_string());
        if let Some(desc) = &request.description {
            params.insert("description".to_string(), desc.clone());
        }
        if let Some(email) = &request.email {
            params.insert("email".to_string(), email.clone());
        }
        params.insert("name".to_string(), request.name.clone());
        params.insert("phoneNo".to_string(), request.phone_no.clone());
        params.insert("token".to_string(), token.token.clone());
        params.insert("traceNumber".to_string(), request.trace_number.clone());

        let request_auth = self.generate_request_auth(&params)?;

        let response = self
            .http_client
            .post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("APIKey", &self.credentials.api_key)
            .header("RequestAuth", request_auth)
            .header("Authorization", token.bearer_token())
            .form(&request)
            .send()
            .await?;

        let transfer_response: SingleTransferResponse = response.json().await?;

        // Accept both A00 (processed) and A01 (requested) as success
        if !transfer_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: transfer_response.status.response_code.clone(),
                message: transfer_response.status.message.clone(),
                description: transfer_response.status.description.clone(),
            });
        }

        Ok(transfer_response)
    }

    /// Transaction status - check the status of a transaction
    pub async fn transaction_status(
        &self,
        request: TransactionStatusRequest,
    ) -> Result<TransactionStatusResponse> {
        let token = self.ensure_authenticated()?;
        let url = self.config.endpoint(endpoints::TRANSACTION_STATUS)?;

        // Build params for RequestAuth
        let mut params = BTreeMap::new();
        params.insert("token".to_string(), token.token.clone());
        params.insert("traceNumber".to_string(), request.trace_number.clone());

        let request_auth = self.generate_request_auth(&params)?;

        let response = self
            .http_client
            .get(url)
            .header("APIKey", &self.credentials.api_key)
            .header("RequestAuth", request_auth)
            .header("Authorization", token.bearer_token())
            .query(&request)
            .send()
            .await?;

        let status_response: TransactionStatusResponse = response.json().await?;

        if !status_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: status_response.status.response_code.clone(),
                message: status_response.status.message.clone(),
                description: status_response.status.description.clone(),
            });
        }

        Ok(status_response)
    }
}
