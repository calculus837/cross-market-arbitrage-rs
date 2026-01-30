use anyhow::Result;
use chrono::Utc;
use hfa_core::{config::{AppConfig, ExecutionMode}, Balance};
use hfa_execution::PaperTradingExecutor;
use hfa_ingestion::{Bet9jaClient, OneXBetClient, PolymarketListener, SportyBetClient, BookmakerClient};
use hfa_strategy::{ArbitrageDetector, RiskManager};
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .init();

    info!("🚀 Starting High-Frequency Arbitrage System");
    info!("================================================");

    // Load configuration
    let config = AppConfig::from_file("config.toml")?;
    info!("✓ Configuration loaded");

    // Validate config (skip private key check for paper trading)
    if config.execution.mode == ExecutionMode::Live {
        config.validate()?;
    }

    // Initialize components
    let detector = Arc::new(ArbitrageDetector::new(config.risk.clone()));
    info!("✓ Arbitrage detector initialized");

    let initial_balance = Balance {
        usdc: Decimal::from_f64_retain(config.execution.paper_initial_balance_usdc)
            .unwrap_or(Decimal::ZERO),
        naira: Decimal::from_f64_retain(config.execution.paper_initial_balance_naira)
            .unwrap_or(Decimal::ZERO),
        ruble: Decimal::from_f64_retain(config.execution.paper_initial_balance_ruble)
            .unwrap_or(Decimal::ZERO),
        updated_at: Utc::now(),
    };

    let risk_manager = Arc::new(RiskManager::new(config.risk.clone(), initial_balance.clone()));
    info!("✓ Risk manager initialized");
    info!("  Initial balance: USDC ${}, Naira ₦{}, Ruble ₽{}",
        initial_balance.usdc,
        initial_balance.naira,
        initial_balance.ruble
    );

    let executor = Arc::new(PaperTradingExecutor::new(initial_balance));
    info!("✓ Paper trading executor initialized");

    info!("================================================");
    info!("🎯 System Status: {}", match config.execution.mode {
        ExecutionMode::Paper => "PAPER TRADING MODE",
        ExecutionMode::Live => "LIVE TRADING MODE",
    });
    info!("================================================\n");

    // Start Polymarket listener
    let polymarket_listener = PolymarketListener::new(config.polymarket.clob_ws_url.clone());
    
    // For demonstration, we'll use mock market IDs
    // In production, you'd fetch these from Polymarket API
    let markets = vec![
        "nfl-chiefs-vs-bills".to_string(),
        "nba-lakers-vs-celtics".to_string(),
    ];

    info!("📡 Starting Polymarket WebSocket listener...");
    let mut polymarket_stream = polymarket_listener.listen(markets.clone()).await?;

    // Start sportsbook polling
    info!("📡 Starting sportsbook aggregators...");
    let detector_clone = detector.clone();
    tokio::spawn(async move {
        let mut poll_interval = interval(Duration::from_secs(1));

        // Create sportsbook clients
        let bet9ja = Bet9jaClient::new("https://web.bet9ja.com".to_string());
        let sportybet = SportyBetClient::new("https://www.sportybet.com/ng".to_string());
        let onexbet = OneXBetClient::new("https://1xbet.com".to_string());

        loop {
            poll_interval.tick().await;

            // Poll each sportsbook (using mock data for now)
            for market_id in &["nfl-chiefs-vs-bills", "nba-lakers-vs-celtics"] {
                if let Ok(quotes) = bet9ja.fetch_odds(market_id).await {
                    for quote in quotes {
                        detector_clone.update_odds(quote);
                    }
                }

                if let Ok(quotes) = sportybet.fetch_odds(market_id).await {
                    for quote in quotes {
                        detector_clone.update_odds(quote);
                    }
                }

                if let Ok(quotes) = onexbet.fetch_odds(market_id).await {
                    for quote in quotes {
                        detector_clone.update_odds(quote);
                    }
                }
            }
        }
    });

    // Main event loop
    let mut scan_interval = interval(Duration::from_millis(500));

    loop {
        tokio::select! {
            // Process Polymarket updates
            Some(quote) = polymarket_stream.recv() => {
                detector.update_odds(quote);
            }

            // Scan for arbitrage opportunities
            _ = scan_interval.tick() => {
                let opportunities = detector.scan_for_opportunities();

                for opp in opportunities {
                    info!("💰 Opportunity: {} -> Edge: {:.2}%",
                        opp.market_id.0,
                        opp.edge_percent
                    );

                    // Risk check
                    let risk_result = risk_manager.check_opportunity(&opp);

                    if risk_result.is_approved() {
                        // Execute trade (paper trading for now)
                        match executor.execute_trade(&opp, 50.0, 25000.0).await {
                            Ok((pm_trade, sb_trade)) => {
                                info!("✅ Trade executed successfully");
                                info!("  Polymarket: {}", pm_trade.id);
                                info!("  Sportsbook: {}", sb_trade.id);

                                // Show updated balance
                                let balance = executor.get_balance().await;
                                info!("  New balance: USDC ${}, Naira ₦{}",
                                    balance.usdc, balance.naira);
                            }
                            Err(e) => {
                                error!("❌ Trade execution failed: {:#}", e);
                            }
                        }
                    } else {
                        warn!("⚠️  Trade rejected by risk manager");
                    }
                }
            }

            // Print stats every 30 seconds
            _ = tokio::time::sleep(Duration::from_secs(30)) => {
                let balance = executor.get_balance().await;
                let trades = executor.get_trade_log().await;
                let pnl = executor.calculate_pnl().await;

                info!("\n📊 System Stats:");
                info!("  Total trades: {}", trades.len() / 2);
                info!("  Balance: USDC ${}, Naira ₦{}, Ruble ₽{}",
                    balance.usdc, balance.naira, balance.ruble);
                info!("  Estimated P&L: ${:.2}\n", pnl);
            }
        }
    }
}
