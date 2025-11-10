use thiserror::Error;

/// Main error type for the Jatelindo Transfer API
#[derive(Debug, Error)]
pub enum JatelindoError {
    /// HTTP request error
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    /// JSON serialization/deserialization error
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// API error with response code
    #[error("API error [{code}]: {message} - {description}")]
    ApiError {
        code: String,
        message: String,
        description: String,
    },

    /// Authentication error
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    /// Invalid parameter error
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    /// URL parsing error
    #[error("URL parsing error: {0}")]
    UrlError(#[from] url::ParseError),

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Generic error
    #[error("Error: {0}")]
    Other(String),
}

/// Result type alias for Jatelindo API operations
pub type Result<T> = std::result::Result<T, JatelindoError>;
