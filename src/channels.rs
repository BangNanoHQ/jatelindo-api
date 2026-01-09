use serde::{Deserialize, Serialize};
use once_cell::sync::Lazy;

/// Represents a Jatelindo transfer channel (bank or e-wallet)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Channel {
    /// Channel ID used in API requests
    pub id: u32,
    /// Full name of the institution
    pub name: String,
    /// Short alias/code (e.g., "BCA", "MANDIRI")
    pub alias: Option<String>,
    /// Channel type
    #[serde(rename = "type")]
    pub channel_type: ChannelType,
}

/// Type of transfer channel
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ChannelType {
    /// Traditional bank
    Bank,
    /// E-wallet service
    EWallet,
}

// Load channels from JSON file at compile time
static CHANNELS_JSON: &str = include_str!("../data/channels.json");

// Parse and cache channels lazily
static CHANNELS: Lazy<Vec<Channel>> = Lazy::new(|| {
    serde_json::from_str(CHANNELS_JSON)
        .expect("Failed to parse channels.json - please check the JSON format")
});

/// Returns the complete list of available Jatelindo transfer channels
/// 
/// This includes both banks and e-wallets supported by the Jatelindo Transfer API.
/// The list is based on the official Jatelindo API documentation v1.6 and loaded from
/// the embedded channels.json file.
pub fn get_channels() -> Vec<Channel> {
    CHANNELS.clone()
}

/// Returns only bank channels (excludes e-wallets)
pub fn get_bank_channels() -> Vec<Channel> {
    get_channels()
        .into_iter()
        .filter(|c| c.channel_type == ChannelType::Bank)
        .collect()
}

/// Returns only e-wallet channels (excludes banks)
pub fn get_ewallet_channels() -> Vec<Channel> {
    get_channels()
        .into_iter()
        .filter(|c| c.channel_type == ChannelType::EWallet)
        .collect()
}

/// Finds a channel by its ID
pub fn get_channel_by_id(id: u32) -> Option<Channel> {
    get_channels().into_iter().find(|c| c.id == id)
}

/// Finds a channel by its alias (case-insensitive)
pub fn get_channel_by_alias(alias: &str) -> Option<Channel> {
    let alias_lower = alias.to_lowercase();
    get_channels()
        .into_iter()
        .find(|c| {
            c.alias
                .as_ref()
                .map(|a| a.to_lowercase() == alias_lower)
                .unwrap_or(false)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_channels() {
        let channels = get_channels();
        assert!(!channels.is_empty());
        assert!(channels.len() >= 15); // At least major banks + e-wallets
    }

    #[test]
    fn test_get_bank_channels() {
        let banks = get_bank_channels();
        assert!(banks.iter().all(|c| c.channel_type == ChannelType::Bank));
    }

    #[test]
    fn test_get_ewallet_channels() {
        let ewallets = get_ewallet_channels();
        assert_eq!(ewallets.len(), 4); // DANA, SHOPEE, GOPAY, OVO
        assert!(ewallets.iter().all(|c| c.channel_type == ChannelType::EWallet));
    }

    #[test]
    fn test_get_channel_by_id() {
        let bca = get_channel_by_id(4);
        assert!(bca.is_some());
        assert_eq!(bca.unwrap().alias, Some("BCA".to_string()));

        let dana = get_channel_by_id(901);
        assert!(dana.is_some());
        assert_eq!(dana.unwrap().channel_type, ChannelType::EWallet);

        let invalid = get_channel_by_id(9999);
        assert!(invalid.is_none());
    }

    #[test]
    fn test_get_channel_by_alias() {
        let bca = get_channel_by_alias("BCA");
        assert!(bca.is_some());
        assert_eq!(bca.unwrap().id, 4);

        let bca_lower = get_channel_by_alias("bca");
        assert!(bca_lower.is_some());
        assert_eq!(bca_lower.unwrap().id, 4);

        let dana = get_channel_by_alias("DANA");
        assert!(dana.is_some());
        assert_eq!(dana.unwrap().id, 901);

        let invalid = get_channel_by_alias("INVALID");
        assert!(invalid.is_none());
    }
}
