/// Example demonstrating how to use the channel list functionality
/// 
/// This example shows:
/// - Getting all available channels (banks + e-wallets)
/// - Filtering by channel type (banks only or e-wallets only)
/// - Finding channels by ID or alias
/// - Displaying channel information

use jatelindo_api::{
    get_channels, get_bank_channels, get_ewallet_channels,
    get_channel_by_id, get_channel_by_alias, ChannelType,
};

fn main() {
    println!("=== Jatelindo Channel List Example ===\n");

    // 1. Get all channels
    let all_channels = get_channels();
    println!("📋 Total channels available: {}", all_channels.len());
    
    let bank_count = all_channels.iter().filter(|c| c.channel_type == ChannelType::Bank).count();
    let ewallet_count = all_channels.iter().filter(|c| c.channel_type == ChannelType::EWallet).count();
    println!("   - Banks: {}", bank_count);
    println!("   - E-wallets: {}\n", ewallet_count);

    // 2. Get only bank channels
    println!("🏦 Bank Channels (first 10):");
    let banks = get_bank_channels();
    for (i, channel) in banks.iter().take(10).enumerate() {
        println!("   {}. [ID: {}] {} ({})", 
            i + 1,
            channel.id, 
            channel.name,
            channel.alias.as_deref().unwrap_or("N/A")
        );
    }
    println!();

    // 3. Get only e-wallet channels
    println!("💳 E-wallet Channels:");
    let ewallets = get_ewallet_channels();
    for channel in ewallets.iter() {
        println!("   [ID: {}] {} ({})", 
            channel.id, 
            channel.name,
            channel.alias.as_deref().unwrap_or("N/A")
        );
    }
    println!();

    // 4. Find channel by ID
    println!("🔍 Finding channels by ID:");
    let channel_ids = vec![4, 3, 5, 6, 901, 902];
    for id in channel_ids {
        if let Some(channel) = get_channel_by_id(id) {
            println!("   ID {}: {} ({})", 
                id, 
                channel.name,
                channel.alias.as_deref().unwrap_or("N/A")
            );
        } else {
            println!("   ID {}: Not found", id);
        }
    }
    println!();

    // 5. Find channel by alias (case-insensitive)
    println!("🔍 Finding channels by alias:");
    let aliases = vec!["BCA", "mandiri", "BNI", "dana", "GOPAY"];
    for alias in aliases {
        if let Some(channel) = get_channel_by_alias(alias) {
            println!("   '{}' → [ID: {}] {}", 
                alias,
                channel.id, 
                channel.name
            );
        } else {
            println!("   '{}' → Not found", alias);
        }
    }
    println!();

    // 6. Display major banks (commonly used)
    println!("⭐ Major Banks (Top 10 by ID):");
    let major_banks = vec![
        ("BCA", 4),
        ("MANDIRI", 3),
        ("BNI", 5),
        ("BRI", 6),
        ("BSI", 7),
        ("CIMB", 9),
        ("PERMATA", 2),
        ("BTN", 8),
        ("DANAMON", 10),
        ("MEGA", 11),
    ];
    
    for (alias, id) in major_banks {
        if let Some(channel) = get_channel_by_id(id) {
            println!("   {} - {} (ID: {})", 
                alias,
                channel.name,
                channel.id
            );
        }
    }
    println!();

    // 7. Example: Building a transfer request
    println!("📝 Example: Preparing a transfer to BCA");
    if let Some(bca) = get_channel_by_alias("BCA") {
        println!("   Channel ID for API: {}", bca.id);
        println!("   Bank Name: {}", bca.name);
        println!("   Alias: {}", bca.alias.as_deref().unwrap_or("N/A"));
        println!("\n   Use channel_id = {} in SingleTransferRequest", bca.id);
    }
    println!();

    // 8. Example: Filtering regional banks
    println!("🏛️  Regional Banks (BPD - Bank Pembangunan Daerah):");
    let regional_banks: Vec<_> = get_bank_channels()
        .into_iter()
        .filter(|c| c.name.contains("BPD") || c.alias.as_ref().map(|a| a.contains("BPD")).unwrap_or(false))
        .take(10)
        .collect();
    
    for channel in regional_banks {
        println!("   [ID: {}] {}", channel.id, channel.name);
    }
    println!();

    // 9. Example: Syariah banks
    println!("🕌 Syariah Banks (first 10):");
    let syariah_banks: Vec<_> = get_bank_channels()
        .into_iter()
        .filter(|c| c.name.to_uppercase().contains("SYARIAH"))
        .take(10)
        .collect();
    
    for channel in syariah_banks {
        println!("   [ID: {}] {}", channel.id, channel.name);
    }
    println!();

    println!("✅ Example completed!");
}
