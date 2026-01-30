use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub polymarket: PolymarketConfig,
    pub sportsbooks: SportsbooksConfig,
    pub risk: RiskConfig,
    pub redis: RedisConfig,
    pub logging: LoggingConfig,
    pub execution: ExecutionConfig,
    pub proxy: Option<ProxyConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolymarketConfig {
    pub clob_ws_url: String,
    pub polygon_rpc: String,
    pub private_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SportsbooksConfig {
    pub bet9ja_url: String,
    pub sportybet_url: String,
    pub onexbet_url: String,
    pub credentials: Option<SportsbookCredentials>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SportsbookCredentials {
    pub bet9ja_username: Option<String>,
    pub bet9ja_password: Option<String>,
    pub sportybet_username: Option<String>,
    pub sportybet_password: Option<String>,
    pub onexbet_username: Option<String>,
    pub onexbet_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskConfig {
    pub min_edge_percent: f64,
    pub max_position_percent: f64,
    pub kelly_fraction: f64,
    pub max_total_exposure: f64,
    pub transaction_costs: TransactionCosts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionCosts {
    pub polygon_gas_gwei: f64,
    pub polymarket_maker_fee: f64,
    pub polymarket_taker_fee: f64,
    pub sportsbook_margin: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub json_output: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub mode: ExecutionMode,
    pub paper_initial_balance_usdc: f64,
    pub paper_initial_balance_naira: f64,
    pub paper_initial_balance_ruble: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecutionMode {
    Paper,
    Live,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub provider: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    /// Load configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let contents = fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&contents)?;
        Ok(config)
    }

    /// Validate configuration for critical errors
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.polymarket.private_key == "YOUR_PRIVATE_KEY_HERE" {
            anyhow::bail!("Please set a valid private key in config.toml");
        }

        if self.risk.min_edge_percent <= 0.0 {
            anyhow::bail!("min_edge_percent must be positive");
        }

        if self.risk.kelly_fraction <= 0.0 || self.risk.kelly_fraction > 1.0 {
            anyhow::bail!("kelly_fraction must be between 0 and 1");
        }

        Ok(())
    }
}
