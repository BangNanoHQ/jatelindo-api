use crate::error::{JatelindoError, Result};
use url::Url;

/// API Configuration
#[derive(Debug, Clone)]
pub struct Config {
    /// Base URL for the API
    pub base_url: Url,
    /// Request timeout in seconds
    pub timeout_secs: u64,
}

impl Config {
    /// Create a new configuration with the given base URL
    pub fn new(base_url: &str) -> Result<Self> {
        let url = Url::parse(base_url)
            .map_err(|e| JatelindoError::ConfigError(format!("Invalid base URL: {}", e)))?;

        Ok(Self {
            base_url: url,
            timeout_secs: 30,
        })
    }

    /// Create configuration for development environment
    /// Uses JATELINDO_DEV_URL environment variable, or defaults to the public dev URL
    pub fn development() -> Result<Self> {
        let url = std::env::var("JATELINDO_DEV_URL")
            .unwrap_or_else(|_| "https://dev-transferonline.fello.id:14890".to_string());
        Self::new(&url)
    }

    /// Create configuration for production environment
    /// Uses JATELINDO_PROD_URL environment variable, or defaults to the production URL
    pub fn production() -> Result<Self> {
        let url = std::env::var("JATELINDO_PROD_URL")
            .unwrap_or_else(|_| "https://transferonline.fello.id:14890".to_string());
        Self::new(&url)
    }

    /// Set custom timeout
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    /// Build endpoint URL
    pub fn endpoint(&self, path: &str) -> Result<Url> {
        self.base_url
            .join(path)
            .map_err(|e| JatelindoError::ConfigError(format!("Failed to build endpoint: {}", e)))
    }
}

/// API Endpoints
pub mod endpoints {
    /// Login endpoint
    pub const LOGIN: &str = "/Api/Host/Transfer/Session/Login";
    
    /// Balance inquiry endpoint
    pub const BALANCE_INQUIRY: &str = "/Api/Host/Transfer/Account/BalanceInquiry";
    
    /// Transaction history endpoint
    pub const TRANSACTION_HISTORY: &str = "/Api/Host/Transfer/Account/TransactionHistory";
    
    /// Inquiry endpoint
    pub const INQUIRY: &str = "/Api/Host/Transfer/Transaction/Inquiry";
    
    /// Single transfer endpoint
    pub const SINGLE_TRANSFER: &str = "/Api/Host/Transfer/Transaction/SingleTransfer";
    
    /// Transaction status endpoint
    pub const TRANSACTION_STATUS: &str = "/Api/Host/Transfer/Transaction/Status";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_creation() {
        let config = Config::development().unwrap();
        assert_eq!(
            config.base_url.as_str(),
            "https://dev-transferonline.fello.id:14991/"
        );
    }

    #[test]
    fn test_endpoint_building() {
        let config = Config::development().unwrap();
        let endpoint = config.endpoint(endpoints::LOGIN).unwrap();
        assert!(endpoint.as_str().contains("/Api/Host/Transfer/Session/Login"));
    }
}
