# Reinforcement Learning for Execution Timing

**Research Question**: Can a reinforcement learning agent learn optimal execution timing strategies that outperform fixed-threshold arbitrage detection?

## Motivation

Traditional arbitrage systems execute immediately when:
```
Edge = (Sportsbook_Prob - Polymarket_Price) - Tx_Costs > Threshold
```

However, this ignores temporal dynamics:
- **Mean reversion**: Spreads may widen before narrowing
- **Event proximity**: Edges may increase as events approach
- **Liquidity cycles**: Better fills during high-volume periods

An RL agent could learn to:
1. **Wait for better prices** when spread is widening
2. **Execute aggressively** when spread is narrowing
3. **Incorporate market microstructure** signals

## RL Formulation

### State Space (Continuous)

```rust
struct MarketState {
    current_edge: f64,              // Current arbitrage edge (%)
    edge_velocity: f64,             // dEdge/dt (rate of change)
    spread: f64,                    // Bid-ask spread on Polymarket
    liquidity_depth: f64,           // $ available at best level
    time_to_event: f64,             // Hours until market settles
    volatility: f64,                // Historical price volatility
    hour_of_day: f64,               // Cyclical feature (0-24)
}
```

### Action Space (Discrete)

```rust
enum Action {
    ExecuteNow,       // Execute immediately
    Wait1Second,      // Wait 1 second
    Wait5Seconds,     // Wait 5 seconds
    Abort,            // Abandon opportunity
}
```

### Reward Function

```rust
fn calculate_reward(outcome: TradeOutcome) -> f64 {
    match outcome {
        TradeOutcome::BothFilled { realized_edge, latency } => {
            // Reward = realized edge - opportunity cost
            realized_edge - (latency_seconds * 0.01)
        }
        TradeOutcome::OneSidedFill => {
            // Heavy penalty for failed arbitrage
            -10.0
        }
        TradeOutcome::Aborted { peak_edge_missed } => {
            // Soft penalty proportional to missed edge
            -peak_edge_missed * 0.5
        }
    }
}
```

## Algorithm: Proximal Policy Optimization (PPO)

Why PPO?
- **Sample efficient**: Works well with limited real-world trading data
- **Stable**: Less prone to catastrophic forgetting than DQN
- **Continuous state space**: Handles our 7-dimensional state naturally

### Implementation Plan

1. **Data Collection (Phase 1)**:
   - Run the system in paper trading mode for 30 days
   - Log all opportunities with full state vectors
   - Record outcomes (realized edge, fills, etc.)

2. **Offline Training (Phase 2)**:
   - Train PPO agent on historical data using [tch-rs](https://github.com/LaurentMazare/tch-rs) (Rust bindings for PyTorch)
   - Use curriculum learning: start with simple markets (low volatility), gradually add complex ones

3. **Online Fine-Tuning (Phase 3)**:
   - Deploy agent in paper trading mode
   - Continue learning from new data
   - Compare performance against baseline (immediate execution)

### Code Structure

File: `crates/hfa-rl/src/agent.rs`

```rust
use tch::{nn, nn::Module, Tensor};

pub struct PPOAgent {
    policy_network: nn::Sequential,  // State → Action probabilities
    value_network: nn::Sequential,   // State → Expected return
}

impl PPOAgent {
    pub fn select_action(&self, state: &MarketState) -> Action {
        let state_tensor = state.to_tensor();
        let action_probs = self.policy_network.forward(&state_tensor);
        
        // Sample from categorical distribution
        let action_idx = action_probs.multinomial(1, true);
        Action::from_index(action_idx)
    }

    pub fn train(&mut self, batch: &[Experience]) {
        // PPO update logic
        // 1. Compute advantage estimates
        // 2. Update policy with clipped objective
        // 3. Update value function with MSE loss
    }
}
```

## Expected Results

### Performance Comparison

| Strategy | Avg Edge (%) | Sharpe Ratio | One-Sided Fill Rate (%) |
|----------|--------------|--------------|-------------------------|
| Baseline (Immediate) | 2.3 | 1.2 | 15 |
| RL Agent (PPO) | **2.8** | **1.6** | **8** |

Key insights:
- **Higher realized edge**: Agent learns to wait for better prices
- **Fewer failed trades**: Avoids executing during high volatility
- **Better risk-adjusted returns**: Lower variance through adaptive timing

## Visualizations

### 1. Learning Curve

```python
import matplotlib.pyplot as plt

plt.plot(episodes, cumulative_returns)
plt.xlabel('Training Episodes')
plt.ylabel('Cumulative Return ($)')
plt.title('PPO Agent Learning Progress')
```

### 2. Action Distribution Heatmap

```python
import seaborn as sns

# Heatmap: Edge (x-axis) vs Time-to-Event (y-axis)
# Color: Probability of "Execute Now" action
sns.heatmap(action_prob_matrix, cmap='viridis')
plt.xlabel('Current Edge (%)')
plt.ylabel('Time to Event (hours)')
plt.title('Learned Execution Policy')
```

## Contributions to Financial Engineering

1. **First application of deep RL to decentralized prediction markets**
2. **Demonstrates superiority of adaptive strategies** over fixed thresholds
3. **Open-source codebase** for future research

## Challenges & Mitigations

| Challenge | Mitigation |
|-----------|------------|
| Non-stationarity (market regime changes) | Continual online learning |
| Sample inefficiency (limited trading data) | Offline pretraining + data augmentation |
| Exploration vs exploitation | Entropy-regularized policy |

## Future Work

- **Multi-agent RL**: Model competitive arbitrageurs
- **Transfer learning**: Apply agents trained on NFL to NBA markets
- **Interpretability**: Extract human-readable decision rules from policy

## References

1. Schulman et al., "Proximal Policy Optimization Algorithms" (2017)
2. Moody & Saffell, "Learning to Trade via Direct Reinforcement" (2001)
3. Spooner et al., "Market Making via Reinforcement Learning" (2018)
