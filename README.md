# Polymarket High-Frequency Arbitrage System

A production-grade, micro-latency arbitrage system built in Rust for detecting and executing cross-market opportunities between Polymarket (decentralized prediction market) and international sportsbooks.

## 🎯 Project Overview

This system is designed as a **PhD Financial Engineering portfolio project**, demonstrating advanced computational finance techniques:

- **Sub-millisecond execution latency** using Rust's zero-cost abstractions
- **Lock-free arbitrage detection** with concurrent data structures
- **Kelly Criterion position sizing** for optimal capital allocation
- **Multi-currency risk management** (USDC, Naira, Ruble)
- **Asynchronous data ingestion** from WebSocket and REST APIs

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     INGESTION LAYER                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  Polymarket  │  │   Bet9ja     │  │   1xBet      │      │
│  │  WebSocket   │  │   Scraper    │  │   Scraper    │      │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘      │
└─────────┼──────────────────┼──────────────────┼─────────────┘
          │                  │                  │
          └─────────┬────────┴──────────────────┘
                    ▼
         ┌──────────────────────┐
         │  Odds Normalization  │
         │   (Probability)      │
         └──────────┬───────────┘
                    ▼
┌─────────────────────────────────────────────────────────────┐
│                     STRATEGY ENGINE                          │
│  ┌──────────────────────┐  ┌──────────────────────┐        │
│  │ Arbitrage Detector   │  │   Risk Manager       │        │
│  │ (Lock-Free DashMap)  │──│  - Kelly Criterion   │        │
│  │                      │  │  - Exposure Limits   │        │
│  └──────────────────────┘  └──────────────────────┘        │
└─────────────────────────┬───────────────────────────────────┘
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                    EXECUTION LAYER                           │
│  ┌──────────────────────┐  ┌──────────────────────┐        │
│  │ Polymarket Signer    │  │ Paper Trading Mode   │        │
│  │ (EIP-712 + Alloy)    │  │ (Safe Testing)       │        │
│  └──────────────────────┘  └──────────────────────┘        │
└─────────────────────────────────────────────────────────────┘
```

## 📦 Crate Structure

- **`hfa-core`**: Shared types, odds normalization, configuration, Redis client
- **`hfa-ingestion`**: Polymarket WebSocket listener, sportsbook scrapers
- **`hfa-strategy`**: Arbitrage detection, risk management, Kelly Criterion
- **`hfa-execution`**: Polymarket signer (EIP-712), paper trading simulator
- **`hfa-daemon`**: Main orchestrator binary

## 🚀 Quick Start

### Prerequisites

1. **Rust** (1.70+):
   ```bash
   rustup update stable
   ```

2. **Redis** (for state management):
   ```bash
   docker run -d -p 6379:6379 redis:7-alpine
   ```

### Configuration

1. Copy and edit `config.toml`:
   ```bash
   # Set your API keys and credentials
   # IMPORTANT: Keep mode = "paper" for testing!
   ```

2. **NEVER commit `config.toml` to version control** (already in `.gitignore`)

### Running in Paper Trading Mode

```bash
cargo run --bin hfa-daemon
```

Expected output:
```
🚀 Starting High-Frequency Arbitrage System
================================================
✓ Configuration loaded
✓ Arbitrage detector initialized
✓ Risk manager initialized
  Initial balance: USDC $1000, Naira ₦500000, Ruble ₽50000
✓ Paper trading executor initialized
================================================
🎯 System Status: PAPER TRADING MODE
================================================

💰 Opportunity: nfl-chiefs-vs-bills -> Edge: 3.45%
✅ Trade executed successfully
  Polymarket: paper-pm-abc123
  Sportsbook: paper-sb-def456
  New balance: USDC $950, Naira ₦475000
```

## 🧪 Testing

Run unit tests:
```bash
cargo test --workspace
```

Run integration tests (requires Redis):
```bash
cargo test --workspace -- --ignored
```

## 🔬 PhD Research Applications

### 1. Latency Analysis

File: [`docs/latency_analysis.md`](docs/latency_analysis.md)

Research question: **"What is the impact of execution latency on arbitrage profitability in decentralized prediction markets?"**

Key metrics:
- WebSocket → normalized odds: <1ms
- Detection → decision: <500μs
- Decision → execution: <10ms (Polymarket), <200ms (sportsbooks)

### 2. Reinforcement Learning Extension

File: [`docs/reinforcement_learning.md`](docs/reinforcement_learning.md)

Future work: **Train an RL agent to learn optimal execution timing**

- **State space**: Current spread, historical volatility, time to event
- **Action space**: Execute now, wait 1s, wait 5s, abort
- **Reward function**: Realized P&L - opportunity cost

## ⚠️ Legal & Risk Warnings

> [!CAUTION]
> **This system interacts with real money and regulated markets**

1. **Jurisdictional Compliance**: Sports betting may be illegal in your jurisdiction
2. **Terms of Service**: Automated betting violates most sportsbook ToS
3. **Account Bans**: Sportsbooks actively detect and ban arbitrage bettors
4. **Capital Risk**: You can lose money due to:
   - One-sided fills (get filled on one leg, not the other)
   - Market movements during execution
   - Settlement delays
   - Account freezes

**Use paper trading mode extensively before risking real capital.**

## 📊 Performance Benchmarks

| Metric | Target | Current |
|--------|--------|---------|
| Polymarket WS latency | <1ms | TBD |
| Arbitrage detection | <500μs | TBD |
| Trade execution | <10ms | TBD |
| Memory usage | <50MB | TBD |

## 🛠️ Production Deployment Checklist

- [ ] Implement real Polymarket EIP-712 signing
- [ ] Reverse-engineer sportsbook APIs (Bet9ja, SportyBet, 1xBet)
- [ ] Add residential proxy support for anti-detection
- [ ] Implement WebSocket reconnection logic
- [ ] Add comprehensive error handling and retries
- [ ] Set up monitoring (Grafana + Prometheus)
- [ ] Implement position tracking and settlement
- [ ] Add historical data logging for backtesting
- [ ] Security audit of private key management
- [ ] Load testing (1000+ concurrent markets)

## 📚 Further Reading

- [Polymarket CLOB API Documentation](https://docs.polymarket.com/)
- [Kelly Criterion](https://en.wikipedia.org/wiki/Kelly_criterion)
- [EIP-712: Typed Structured Data Hashing and Signing](https://eips.ethereum.org/EIPS/eip-712)
- [Alloy-rs: High-performance Ethereum library](https://github.com/alloy-rs/alloy)

## 📝 License

MIT License - See LICENSE file for details

## 🤝 Contributing

This is a personal research project. If you find bugs or have suggestions, feel free to open an issue.

---

**Built with ❤️ and Rust for Financial Engineering research**
