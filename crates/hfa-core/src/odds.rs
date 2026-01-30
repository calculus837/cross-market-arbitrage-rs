use serde::{Deserialize, Serialize};

/// Type of odds format used by different bookmakers
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum OddsType {
    /// Decimal odds (European format): 2.5 means you get 2.5x your stake
    Decimal,
    /// American odds: +200 or -150
    American,
    /// Fractional odds (UK format): 5/2
    Fractional,
    /// Polymarket format: 0.60 = 60% probability
    Polymarket,
}

/// Convert any odds format to implied probability (0.0 to 1.0)
///
/// # Arguments
/// * `odds_type` - The format of the input odds
/// * `value` - The odds value
///
/// # Returns
/// Implied probability as a float between 0.0 and 1.0
///
/// # Example
/// ```
/// use hfa_core::odds::{to_implied_prob, OddsType};
///
/// let prob = to_implied_prob(OddsType::Decimal, 2.0);
/// assert!((prob - 0.5).abs() < 0.001);
/// ```
pub fn to_implied_prob(odds_type: OddsType, value: f64) -> f64 {
    match odds_type {
        OddsType::Decimal => {
            if value <= 1.0 {
                return 0.0; // Invalid decimal odds
            }
            1.0 / value
        }
        OddsType::American => {
            if value > 0.0 {
                // Positive American odds (underdog)
                100.0 / (value + 100.0)
            } else if value < 0.0 {
                // Negative American odds (favorite)
                value.abs() / (value.abs() + 100.0)
            } else {
                0.5 // Even odds
            }
        }
        OddsType::Fractional => {
            // For fractional odds like 5/2, value should be 2.5 (the decimal equivalent)
            // If you receive the fraction as a ratio, convert first
            if value <= 0.0 {
                return 0.0;
            }
            1.0 / (value + 1.0)
        }
        OddsType::Polymarket => {
            // Already a probability, clamp to [0, 1]
            value.max(0.0).min(1.0)
        }
    }
}

/// Calculate the overround (bookmaker margin) from a set of odds
///
/// Overround > 1.0 means the bookmaker has built in a margin.
/// A fair market would have overround = 1.0
///
/// # Example
/// ```
/// use hfa_core::odds::calculate_overround;
///
/// let probs = vec![0.45, 0.55]; // Fair odds would sum to 1.0
/// let overround = calculate_overround(&probs);
/// assert!((overround - 1.0).abs() < 0.001);
/// ```
pub fn calculate_overround(implied_probs: &[f64]) -> f64 {
    implied_probs.iter().sum()
}

/// Check if a set of probabilities represents an arbitrage opportunity
///
/// Returns true if you can guarantee profit by betting on all outcomes
pub fn is_arbitrage(implied_probs: &[f64]) -> bool {
    calculate_overround(implied_probs) < 1.0
}

/// Calculate the optimal stake distribution for an arbitrage opportunity
///
/// Returns the fraction of total bankroll to bet on each outcome
pub fn calculate_arb_stakes(implied_probs: &[f64], total_bankroll: f64) -> Vec<f64> {
    let total_inv_prob: f64 = implied_probs.iter().map(|p| 1.0 / p).sum();
    
    implied_probs
        .iter()
        .map(|p| {
            let fraction = (1.0 / p) / total_inv_prob;
            fraction * total_bankroll
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decimal_odds_conversion() {
        let prob = to_implied_prob(OddsType::Decimal, 2.0);
        assert!((prob - 0.5).abs() < 0.001);

        let prob = to_implied_prob(OddsType::Decimal, 4.0);
        assert!((prob - 0.25).abs() < 0.001);
    }

    #[test]
    fn test_american_odds_conversion() {
        // +200 (underdog)
        let prob = to_implied_prob(OddsType::American, 200.0);
        assert!((prob - 0.3333).abs() < 0.001);

        // -150 (favorite)
        let prob = to_implied_prob(OddsType::American, -150.0);
        assert!((prob - 0.6).abs() < 0.001);
    }

    #[test]
    fn test_polymarket_odds() {
        let prob = to_implied_prob(OddsType::Polymarket, 0.65);
        assert!((prob - 0.65).abs() < 0.001);
    }

    #[test]
    fn test_overround_calculation() {
        let fair_probs = vec![0.5, 0.5];
        assert!((calculate_overround(&fair_probs) - 1.0).abs() < 0.001);

        let bookmaker_probs = vec![0.55, 0.55]; // 10% margin
        assert!(calculate_overround(&bookmaker_probs) > 1.0);
    }

    #[test]
    fn test_arbitrage_detection() {
        let arb_probs = vec![0.48, 0.48]; // Sum < 1.0 = arb opportunity
        assert!(is_arbitrage(&arb_probs));

        let no_arb_probs = vec![0.52, 0.52]; // Sum > 1.0 = no arb
        assert!(!is_arbitrage(&no_arb_probs));
    }

    #[test]
    fn test_arb_stake_calculation() {
        let probs = vec![0.48, 0.48];
        let bankroll = 1000.0;
        let stakes = calculate_arb_stakes(&probs, bankroll);
        
        // Should sum to total bankroll
        let total_stake: f64 = stakes.iter().sum();
        assert!((total_stake - bankroll).abs() < 0.01);
    }
}
