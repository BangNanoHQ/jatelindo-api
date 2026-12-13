use crate::auth::{generate_request_auth, Credentials};
use crate::config::{endpoints, Config};
use crate::error::{JatelindoError, Result};
use crate::transfer::*;
use reqwest::Client as HttpClient;
use std::collections::BTreeMap;
use std::time::Duration;

/// Main client for interacting with the Jatelindo Transfer API
/// 
/// This client is fully stateless - it does not store session tokens.
/// The consumer is responsible for managing tokens (e.g., in Postgres, Redis, or memory).
/// 
/// Configuration is read from environment variables:
/// - JATELINDO_ENV: "development" or "production" (defaults to "development")
/// - JATELINDO_URL: Base URL for the API (optional, uses defaults based on environment)
/// - JATELINDO_TIMEOUT_SECONDS: The longest a call may take (defaults to 55).
///   A transfer that timed out may have been sent: ask for its status, never
///   send it again.
/// 
/// Typical usage:
/// ```rust
/// let client = JatelindoClient::new(credentials)?;
/// 
/// // Login returns a token string
/// let token = client.login().await?;
/// 
/// // Store token however you want (DB, cache, etc.)
/// save_token_to_db(&token).await?;
/// 
/// // Use token for operations
/// let balance = client.balance_inquiry(&token).await?;
/// let inquiry = client.inquiry(&token, request).await?;
/// let transfer = client.single_transfer(&token, request).await?;
/// ```
#[derive(Debug, Clone)]
pub struct JatelindoClient {
    config: Config,
    credentials: Credentials,
    http_client: HttpClient,
}

impl JatelindoClient {
    /// Create a new Jatelindo API client from environment variables
    /// 
    /// Reads configuration from:
    /// - JATELINDO_ENV: "development" or "production" (defaults to "development")
    /// - JATELINDO_URL: Base URL for the API (optional, uses defaults based on environment)
    /// 
    /// Development environment automatically:
    /// - Accepts invalid SSL certificates (for self-signed certs)
    /// - Uses HTTP/1.1 only (server compatibility)
    /// - Disables connection pooling
    /// - Uses title case headers
    pub fn new(credentials: Credentials) -> Result<Self> {
        let config = Config::from_env()?;
        
        let http_client = if config.is_development() {
            // Development client accepts invalid certificates (self-signed, etc.)
            // Use HTTP/1.1 only - server doesn't support HTTP/2 properly
            // Disable connection pooling and use title case headers for compatibility
            HttpClient::builder()
                .timeout(Duration::from_secs(config.timeout_secs))
                .danger_accept_invalid_certs(true)
                .http1_only()
                .pool_max_idle_per_host(0)
                .http1_title_case_headers()
                .build()
                .map_err(|e| JatelindoError::ConfigError(format!("Failed to build HTTP client: {}", e)))?
        } else {
            // Production client with standard settings
            HttpClient::builder()
                .timeout(Duration::from_secs(config.timeout_secs))
                .build()
                .map_err(|e| JatelindoError::ConfigError(format!("Failed to build HTTP client: {}", e)))?
        };

        Ok(Self {
            config,
            credentials,
            http_client,
        })
    }

    /// One per call, as ureq's own functions do: no connection is reused, so
    /// no request is repeated on a stale one. The limit covers the whole call,
    /// from connecting to the last byte of the answer.
    fn agent(&self) -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(self.config.timeout_secs))
            .build()
    }

    /// Login and return a session token string
    /// 
    /// The token is NOT stored in the client. The caller is responsible for
    /// storing and managing the token (e.g., in a database, cache, or memory).
    /// 
    /// Token is valid for approximately 15 minutes.
    /// 
    /// Uses ureq instead of reqwest because the server requires exact header casing (APIKey)
    /// which reqwest cannot provide due to its internal header normalization.
    pub async fn login(&self) -> Result<String> {
        let url = self.config.endpoint(endpoints::LOGIN)?;
        let url_string = url.to_string();
        let api_key = self.credentials.api_key.clone();
        let basic_auth = self.credentials.basic_auth();
        let agent = self.agent();

        // Use ureq in a blocking task since it's synchronous
        let login_response = tokio::task::spawn_blocking(move || {
            // ureq preserves exact header casing
            let response = agent
                .post(&url_string)
                .set("APIKey", &api_key) // Exact casing preserved!
                .set("Authorization", &format!("Basic {}", basic_auth))
                .set("Content-Length", "0")
                .call()
                .map_err(|e| JatelindoError::Other(format!("ureq request failed: {}", e)))?;

            // Parse the JSON response
            let login_response: LoginResponse = response
                .into_json()
                .map_err(|e| JatelindoError::Other(format!("JSON parse error: {}", e)))?;

            Ok::<LoginResponse, JatelindoError>(login_response)
        })
        .await
        .map_err(|e| JatelindoError::Other(format!("Task join error: {}", e)))??;

        // Check if login was successful
        if !login_response.is_success() {
            return Err(JatelindoError::ApiError {
                code: login_response.status.response_code.clone(),
                message: login_response.status.message.clone(),
                description: login_response.status.description.clone(),
            });
        }

        // Return just the token string
        login_response.token()
            .ok_or_else(|| JatelindoError::Other("Login response missing token".to_string()))
            .map(|s| s.to_string())
    }

    /// Helper to generate RequestAuth header
    fn generate_request_auth(&self, params: &BTreeMap<String, String>) -> Result<String> {
        let hashed_secret = self.credentials.hashed_secret();
        generate_request_auth(&hashed_secret, params)
    }

    /// Helper method to make POST requests with ureq (preserves exact header casing)
    async fn ureq_post_json<T: serde::de::DeserializeOwned + Send + 'static>(
        agent: ureq::Agent,
        url: String,
        api_key: String,
        headers: Vec<(&'static str, String)>,
        form_data: Option<String>,
    ) -> Result<T> {
        tokio::task::spawn_blocking(move || {
            let mut request = agent.post(&url).set("APIKey", &api_key);
            
            // Add additional headers
            for (key, value) in headers {
                request = request.set(key, &value);
            }
            
            // Send request with or without form data
            let response = if let Some(data) = form_data {
                request
                    .set("Content-Type", "application/x-www-form-urlencoded")
                    .send_string(&data)
            } else {
                request.set("Content-Length", "0").call()
            }
            .map_err(|e| JatelindoError::Other(format!("ureq request failed: {}", e)))?;

            // Get response body as string first for better error messages
            let body = response
                .into_string()
                .map_err(|e| JatelindoError::Other(format!("Failed to read response: {}", e)))?;

            // Try to parse JSON
            serde_json::from_str(&body)
                .map_err(|e| JatelindoError::Other(format!("JSON parse error: {}. Response body: {}", e, body)))
        })
        .await
        .map_err(|e| JatelindoError::Other(format!("Task join error: {}", e)))?
    }

    /// Helper method to make GET requests with ureq (preserves exact header casing)
    async fn ureq_get_json<T: serde::de::DeserializeOwned + Send + 'static>(
        agent: ureq::Agent,
        url: String,
        api_key: String,
        headers: Vec<(&'static str, String)>,
    ) -> Result<T> {
        tokio::task::spawn_blocking(move || {
            let mut request = agent.get(&url).set("APIKey", &api_key);
            
            // Add additional headers
            for (key, value) in headers {
                request = request.set(key, &value);
            }
            
            let response = request
                .call()
                .map_err(|e| JatelindoError::Other(format!("ureq request failed: {}", e)))?;

            // Get response body as string first for better error messages
            let body = response
                .into_string()
                .map_err(|e| JatelindoError::Other(format!("Failed to read response: {}", e)))?;

            // Try to parse JSON
            serde_json::from_str(&body)
                .map_err(|e| JatelindoError::Other(format!("JSON parse error: {}. Response body: {}", e, body)))
        })
        .await
        .map_err(|e| JatelindoError::Other(format!("Task join error: {}", e)))?
    }

    /// Balance inquiry - check account balance
    /// 
    /// Requires a valid session token obtained from `login()`.
    pub async fn balance_inquiry(&self, token: &str) -> Result<BalanceInquiryResponse> {
        let url = self.config.endpoint(endpoints::BALANCE_INQUIRY)?.to_string();

        // Generate RequestAuth with APIKey and token (from Postman collection)
        let mut params = BTreeMap::new();
        params.insert("APIKey".to_string(), self.credentials.api_key.clone());
        params.insert("token".to_string(), token.to_string());
        let request_auth = self.generate_request_auth(&params)?;

        let headers = vec![
            ("RequestAuth", request_auth),
            ("Authorization", format!("Bearer {}", token)),
        ];

        let balance_response: BalanceInquiryResponse = Self::ureq_post_json(
            self.agent(),
            url,
            self.credentials.api_key.clone(),
            headers,
            None, // No form data
        )
        .await?;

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
    /// 
    /// Requires a valid session token obtained from `login()`.
    pub async fn transaction_history(
        &self,
        token: &str,
        request: TransactionHistoryRequest,
    ) -> Result<TransactionHistoryResponse> {
        let url = self.config.endpoint(endpoints::TRANSACTION_HISTORY)?.to_string();

        // Serialize request to URL-encoded form data
        let form_data = serde_urlencoded::to_string(&request)
            .map_err(|e| JatelindoError::Other(format!("Form encoding error: {}", e)))?;

        let headers = vec![
            ("Authorization", format!("Bearer {}", token)),
        ];

        let history_response: TransactionHistoryResponse = Self::ureq_post_json(
            self.agent(),
            url,
            self.credentials.api_key.clone(),
            headers,
            Some(form_data),
        )
        .await?;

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
    /// 
    /// Requires a valid session token obtained from `login()`.
    pub async fn inquiry(&self, token: &str, request: InquiryRequest) -> Result<InquiryResponse> {
        let url = self.config.endpoint(endpoints::INQUIRY)?.to_string();

        // Build params for RequestAuth (alphabetically ordered) - includes form params + APIKey + token
        let mut params = BTreeMap::new();
        params.insert("accountNo".to_string(), request.account_no.clone());
        params.insert("amount".to_string(), request.amount.to_string());
        params.insert("APIKey".to_string(), self.credentials.api_key.clone());
        params.insert("channelId".to_string(), request.channel_id.to_string());
        if let Some(desc) = &request.description {
            params.insert("description".to_string(), desc.clone());
        }
        if let Some(email) = &request.email {
            params.insert("email".to_string(), email.clone());
        }
        params.insert("name".to_string(), request.name.clone());
        params.insert("phoneNo".to_string(), request.phone_no.clone());
        params.insert("token".to_string(), token.to_string());

        let request_auth = self.generate_request_auth(&params)?;

        // Serialize request to URL-encoded form data
        let form_data = serde_urlencoded::to_string(&request)
            .map_err(|e| JatelindoError::Other(format!("Form encoding error: {}", e)))?;

        let headers = vec![
            ("RequestAuth", request_auth),
            ("Authorization", format!("Bearer {}", token)),
        ];

        let inquiry_response: InquiryResponse = Self::ureq_post_json(
            self.agent(),
            url,
            self.credentials.api_key.clone(),
            headers,
            Some(form_data),
        )
        .await?;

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
    /// 
    /// Requires a valid session token obtained from `login()`.
    /// IMPORTANT: You must call `inquiry()` before calling this method.
    pub async fn single_transfer(
        &self,
        token: &str,
        request: SingleTransferRequest,
    ) -> Result<SingleTransferResponse> {
        let url = self.config.endpoint(endpoints::SINGLE_TRANSFER)?.to_string();

        // Build params for RequestAuth (alphabetically ordered) - includes form params + APIKey + token
        let mut params = BTreeMap::new();
        params.insert("accountNo".to_string(), request.account_no.clone());
        params.insert("amount".to_string(), request.amount.to_string());
        params.insert("APIKey".to_string(), self.credentials.api_key.clone());
        params.insert("channelId".to_string(), request.channel_id.to_string());
        if let Some(desc) = &request.description {
            params.insert("description".to_string(), desc.clone());
        }
        if let Some(email) = &request.email {
            params.insert("email".to_string(), email.clone());
        }
        params.insert("name".to_string(), request.name.clone());
        params.insert("phoneNo".to_string(), request.phone_no.clone());
        params.insert("token".to_string(), token.to_string());
        params.insert("traceNumber".to_string(), request.trace_number.clone());

        let request_auth = self.generate_request_auth(&params)?;

        // Serialize request to URL-encoded form data
        let form_data = serde_urlencoded::to_string(&request)
            .map_err(|e| JatelindoError::Other(format!("Form encoding error: {}", e)))?;

        let headers = vec![
            ("RequestAuth", request_auth),
            ("Authorization", format!("Bearer {}", token)),
        ];

        let transfer_response: SingleTransferResponse = Self::ureq_post_json(
            self.agent(),
            url,
            self.credentials.api_key.clone(),
            headers,
            Some(form_data),
        )
        .await?;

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
    /// 
    /// Requires a valid session token obtained from `login()`.
    pub async fn transaction_status(
        &self,
        token: &str,
        request: TransactionStatusRequest,
    ) -> Result<TransactionStatusResponse> {
        let url = self.config.endpoint(endpoints::TRANSACTION_STATUS)?;

        // Build params for RequestAuth - includes APIKey + token + traceNumber
        let mut params = BTreeMap::new();
        params.insert("APIKey".to_string(), self.credentials.api_key.clone());
        params.insert("token".to_string(), token.to_string());
        params.insert("traceNumber".to_string(), request.trace_number.clone());

        let request_auth = self.generate_request_auth(&params)?;

        // Serialize request to URL-encoded form data
        let form_data = serde_urlencoded::to_string(&request)
            .map_err(|e| JatelindoError::Other(format!("Form encoding error: {}", e)))?;

        let headers = vec![
            ("RequestAuth", request_auth),
            ("Authorization", format!("Bearer {}", token)),
        ];

        let status_response: TransactionStatusResponse = Self::ureq_post_json(
            self.agent(),
            url.to_string(),
            self.credentials.api_key.clone(),
            headers,
            Some(form_data),
        )
        .await?;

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
