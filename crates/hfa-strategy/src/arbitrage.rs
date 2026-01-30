use chrono::Utc;
use dashmap::DashMap;
use hfa_core::{ArbOpportunity, BookmakerSource, MarketId, OddsQuote, OutcomeId, config::RiskConfig};
use std::sync::Arc;
use tracing::{debug, info};

/// Lock-free arbitrage detector using concurrent hashmap
pub struct ArbitrageDetector {
    /// Latest odds from each source, indexed by (market_id, outcome_id, source)
    latest_odds: Arc<DashMap<(MarketId, OutcomeId, BookmakerSource), OddsQuote>>,
    risk_config: RiskConfig,
}

impl ArbitrageDetector {
    pub fn new(risk_config: RiskConfig) -> Self {
        Self {
            latest_odds: Arc::new(DashMap::new()),
            risk_config,
        }
    }

    /// Update the internal state with a new odds quote
    pub fn update_odds(&self, quote: OddsQuote) {
        let key = (
            quote.market_id.clone(),
            quote.outcome_id.clone(),
            quote.source,
        );

        self.latest_odds.insert(key, quote);
    }

    /// Scan for arbitrage opportunities between Polymarket and sportsbooks
    ///
    /// Returns opportunities where:
    /// Edge = (Sportsbook_Prob - Polymarket_Price) - Transaction_Costs > min_edge
    pub fn scan_for_opportunities(&self) -> Vec<ArbOpportunity> {
        let mut opportunities = Vec::new();

        // Group odds by (market_id, outcome_id)
        let mut grouped: std::collections::HashMap<
            (MarketId, OutcomeId),
            Vec<OddsQuote>,
        > = std::collections::HashMap::new();

        for entry in self.latest_odds.iter() {
            let key = (entry.key().0.clone(), entry.key().1.clone());
            grouped.entry(key).or_insert_with(Vec::new).push(entry.value().clone());
        }

        // For each market/outcome, check if there's an arbitrage between Polymarket and sportsbooks
        for ((market_id, outcome_id), quotes) in grouped {
            let polymarket_quote = quotes
                .iter()
                .find(|q| q.source == BookmakerSource::Polymarket);

            let sportsbook_quotes: Vec<_> = quotes
                .iter()
                .filter(|q| q.source != BookmakerSource::Polymarket)
                .collect();

            if let Some(pm_quote) = polymarket_quote {
                for sb_quote in sportsbook_quotes {
                    if let Some(opp) = self.calculate_opportunity(
                        &market_id,
                        &outcome_id,
                        pm_quote,
                        sb_quote,
                    ) {
                        opportunities.push(opp);
                    }
                }
            }
        }

        opportunities
    }

    fn calculate_opportunity(
        &self,
        market_id: &MarketId,
        outcome_id: &OutcomeId,
        polymarket_quote: &OddsQuote,
        sportsbook_quote: &OddsQuote,
    ) -> Option<ArbOpportunity> {
        let pm_price = polymarket_quote.implied_probability;
        let sb_prob = sportsbook_quote.implied_probability;

        // Calculate transaction costs
        let tx_costs = self.calculate_transaction_costs(pm_price);

        // Edge = Expected profit percentage
        // If sportsbook has higher implied probability, we can:
        // 1. Buy YES on Polymarket at pm_price
        // 2. Bet NO on sportsbook (implicitly at 1 - sb_prob)
        let raw_edge = sb_prob - pm_price;
        let edge_after_costs = raw_edge - tx_costs;

        debug!(
            "Market {} Outcome {}: PM={:.3}, SB={:.3}, Edge={:.2}%",
            market_id.0,
            outcome_id.0,
            pm_price,
            sb_prob,
            edge_after_costs * 100.0
        );

        // Check if edge meets minimum threshold
        let min_edge = self.risk_config.min_edge_percent / 100.0;
        if edge_after_costs < min_edge {
            return None;
        }

        // Check liquidity
        if let Some(liquidity) = polymarket_quote.liquidity_available {
            if liquidity < 100.0 {
                // Minimum $100 liquidity
                debug!("Insufficient liquidity: ${:.2}", liquidity);
                return None;
            }
        }

        info!(
            "🎯 Arbitrage opportunity found! Edge: {:.2}%",
            edge_after_costs * 100.0
        );

        Some(ArbOpportunity {
            market_id: market_id.clone(),
            outcome_id: outcome_id.clone(),
            polymarket_price: pm_price,
            sportsbook_price: sb_prob,
            sportsbook_source: sportsbook_quote.source,
            edge_percent: edge_after_costs * 100.0,
            recommended_stake_usdc: 0.0, // Will be calculated by risk manager
            recommended_stake_sportsbook: 0.0,
            detected_at: Utc::now(),
        })
    }

    fn calculate_transaction_costs(&self, pm_price: f64) -> f64 {
        let costs = &self.risk_config.transaction_costs;

        // Polygon gas (estimate ~$0.01 per trade)
        let gas_cost_usd = 0.01;
        
        // Polymarket fees (assume taker fee of 0.5%)
        let pm_fee = costs.polymarket_taker_fee;

        // Sportsbook margin (built into their odds, estimate 7%)
        let sb_margin = costs.sportsbook_margin;

        // Total cost as a fraction of stake
        // For a $100 bet: $0.01 gas + $0.50 PM fee + $7 SB margin = ~7.5%
        let total_cost_fraction = (gas_cost_usd / 100.0) + pm_fee + sb_margin;

        total_cost_fraction
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hfa_core::{MarketId, OutcomeId, config::{RiskConfig, TransactionCosts}};

    fn mock_risk_config() -> RiskConfig {
        RiskConfig {
            min_edge_percent: 2.0,
            max_position_percent: 10.0,
            kelly_fraction: 0.25,
            max_total_exposure: 80.0,
            transaction_costs: TransactionCosts {
                polygon_gas_gwei: 50.0,
                polymarket_maker_fee: 0.002,
                polymarket_taker_fee: 0.005,
                sportsbook_margin: 0.05,
            },
        }
    }

    #[test]
    fn test_arbitrage_detection() {
        let detector = ArbitrageDetector::new(mock_risk_config());

        // Create mock quotes
        let pm_quote = OddsQuote {
            market_id: MarketId("test-market".to_string()),
            outcome_id: OutcomeId("home-win".to_string()),
            source: BookmakerSource::Polymarket,
            implied_probability: 0.45, // 45% on Polymarket
            raw_odds: 0.45,
            liquidity_available: Some(1000.0),
            timestamp: Utc::now(),
        };

        let sb_quote = OddsQuote {
            market_id: MarketId("test-market".to_string()),
            outcome_id: OutcomeId("home-win".to_string()),
            source: BookmakerSource::Bet9ja,
            implied_probability: 0.55, // 55% on Bet9ja (10% raw edge!)
            raw_odds: 1.82,
            liquidity_available: None,
            timestamp: Utc::now(),
        };

        detector.update_odds(pm_quote);
        detector.update_odds(sb_quote);

        let opportunities = detector.scan_for_opportunities();

        assert!(!opportunities.is_empty());
        assert!(opportunities[0].edge_percent > 2.0);
    }

    #[test]
    fn test_no_arbitrage_when_edge_too_small() {
        let detector = ArbitrageDetector::new(mock_risk_config());

        let pm_quote = OddsQuote {
            market_id: MarketId("test-market".to_string()),
            outcome_id: OutcomeId("home-win".to_string()),
            source: BookmakerSource::Polymarket,
            implied_probability: 0.49,
            raw_odds: 0.49,
            liquidity_available: Some(1000.0),
            timestamp: Utc::now(),
        };

        let sb_quote = OddsQuote {
            market_id: MarketId("test-market".to_string()),
            outcome_id: OutcomeId("home-win".to_string()),
            source: BookmakerSource::Bet9ja,
            implied_probability: 0.50, // Only 1% edge, after costs will be negative
            raw_odds: 2.0,
            liquidity_available: None,
            timestamp: Utc::now(),
        };

        detector.update_odds(pm_quote);
        detector.update_odds(sb_quote);

        let opportunities = detector.scan_for_opportunities();

        assert!(opportunities.is_empty());
    }
}
