use crate::error::{JatelindoError, Result};
use url::Url;

/// API Configuration
#[derive(Debug, Clone)]
pub struct Config {
    /// Base URL for the API
    pub base_url: Url,
    /// Request timeout in seconds
    pub timeout_secs: u64,
    /// Environment (development or production)
    pub environment: Environment,
}

/// Environment type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
}

impl Config {
    /// Create a new configuration from environment variables
    /// 
    /// Reads:
    /// - JATELINDO_ENV: "development" or "production" (defaults to "development")
    /// - JATELINDO_URL: Base URL for the API (required)
    /// 
    /// If JATELINDO_URL is not set, uses default URLs based on environment:
    /// - Development: https://dev-transferonline.fello.id:14890
    /// - Production: https://transferonline.fello.id:14890
    pub fn from_env() -> Result<Self> {
        let env_str = std::env::var("JATELINDO_ENV")
            .unwrap_or_else(|_| "development".to_string());
        
        let environment = match env_str.to_lowercase().as_str() {
            "production" | "prod" => Environment::Production,
            "development" | "dev" => Environment::Development,
            _ => {
                return Err(JatelindoError::ConfigError(
                    format!("Invalid JATELINDO_ENV value: '{}'. Must be 'development' or 'production'", env_str)
                ));
            }
        };

        let default_url = match environment {
            Environment::Development => "https://dev-transferonline.fello.id:14890",
            Environment::Production => "https://transferonline.fello.id:14890",
        };

        let url_str = std::env::var("JATELINDO_URL")
            .unwrap_or_else(|_| default_url.to_string());
        
        let url = Url::parse(&url_str)
            .map_err(|e| JatelindoError::ConfigError(format!("Invalid JATELINDO_URL: {}", e)))?;

        Ok(Self {
            base_url: url,
            timeout_secs: std::env::var("JATELINDO_TIMEOUT_SECONDS")
                .ok()
                .and_then(|s| s.parse().ok())
                .filter(|s| *s > 0)
                .unwrap_or(55),
            environment,
        })
    }

    /// Set custom timeout
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    /// Check if this is a development environment
    pub fn is_development(&self) -> bool {
        self.environment == Environment::Development
    }

    /// Check if this is a production environment
    pub fn is_production(&self) -> bool {
        self.environment == Environment::Production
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
    pub const LOGIN: &str = "Host/Transfer/Session/Login";
    
    /// Balance inquiry endpoint
    pub const BALANCE_INQUIRY: &str = "Host/Transfer/Account/BalanceInquiry";
    
    /// Transaction history endpoint
    pub const TRANSACTION_HISTORY: &str = "Host/Transfer/Account/TransactionHistory";
    
    /// Inquiry endpoint
    pub const INQUIRY: &str = "Host/Transfer/Transaction/Inquiry";
    
    /// Single transfer endpoint
    pub const SINGLE_TRANSFER: &str = "Host/Transfer/Transaction/SingleTransfer";
    
    /// Transaction status endpoint
    pub const TRANSACTION_STATUS: &str = "Host/Transfer/Transaction/Status";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_from_env() {
        unsafe {
            std::env::set_var("JATELINDO_ENV", "development");
            std::env::set_var("JATELINDO_URL", "https://dev-transferonline.fello.id:14890");
        }
        
        let config = Config::from_env().unwrap();
        assert_eq!(config.environment, Environment::Development);
        assert!(config.is_development());
    }

    #[test]
    fn test_endpoint_building() {
        unsafe {
            std::env::set_var("JATELINDO_ENV", "development");
            std::env::set_var("JATELINDO_URL", "https://dev-transferonline.fello.id:14890");
        }
        
        let config = Config::from_env().unwrap();
        let endpoint = config.endpoint(endpoints::LOGIN).unwrap();
        assert!(endpoint.as_str().contains("Host/Transfer/Session/Login"));
    }
}
