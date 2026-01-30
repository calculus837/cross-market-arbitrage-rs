# Setup Guide

## Quick Start (Windows)

### 1. Install Rust

```powershell
# Install via winget
winget install Rustlang.Rustup

# Or download installer from: https://rustup.rs/
# After installation, restart your terminal

# Verify installation
rustc --version  # Should show: rustc 1.xx.x
cargo --version  # Should show: cargo 1.xx.x
```

### 2. Install Redis (for state management)

**Option A: Docker (Recommended)**
```powershell
# Install Docker Desktop if not already installed
winget install Docker.DockerDesktop

# Start Redis container
docker run -d -p 6379:6379 --name redis redis:7-alpine
```

**Option B: Native Windows**
```powershell
# Install via winget
winget install Redis.Redis

# Start Redis
redis-server
```

### 3. Build the Project

```powershell
cd C:\Users\Kabir\.gemini\antigravity\scratch\polymarket-hfa

# Build all crates (first build will take 5-10 minutes)
cargo build --workspace

# Build in release mode (optimized)
cargo build --workspace --release
```

### 4. Run Paper Trading Mode

```powershell
# Run the daemon
cargo run --bin hfa-daemon

# Or run the optimized release build
cargo run --release --bin hfa-daemon
```

### 5. Expected Output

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

📡 Starting Polymarket WebSocket listener...
📡 Starting sportsbook aggregators...

💰 Opportunity: nfl-chiefs-vs-bills -> Edge: 3.45%
✅ Risk check passed: USDC $50.00, Edge 3.45%
📝 [PAPER] Executing arbitrage:
  Market: nfl-chiefs-vs-bills
  Polymarket: $50.00 @ 0.450
  Bet9ja: ₦25000.00 @ 0.550
  Expected Edge: 3.45%
✅ Trade executed successfully
  Polymarket: paper-pm-abc123
  Sportsbook: paper-sb-def456
  New balance: USDC $950, Naira ₦475000

📊 System Stats:
  Total trades: 1
  Balance: USDC $950, Naira ₦475000, Ruble ₽50000
  Estimated P&L: $1.75
```

## Configuration

Edit `config.toml` before running:

```toml
[execution]
mode = "paper"  # KEEP THIS FOR TESTING! Change to "live" only after extensive testing

[risk]
min_edge_percent = 3.0          # Minimum 3% edge after costs
max_position_percent = 10.0     # Max 10% of bankroll per trade
kelly_fraction = 0.25           # Use 25% of full Kelly (conservative)

[execution]
paper_initial_balance_usdc = 1000.0
paper_initial_balance_naira = 500000.0  # ~$650 at ₦770/$
paper_initial_balance_ruble = 50000.0   # ~$500 at ₽100/$
```

## Running Tests

```powershell
# Run all unit tests
cargo test --workspace

# Run tests with output
cargo test --workspace -- --nocapture

# Run integration tests (requires Redis running)
cargo test --workspace -- --ignored

# Run tests for specific crate
cargo test --package hfa-core
cargo test --package hfa-strategy
```

## Troubleshooting

### "cargo: The term 'cargo' is not recognized"

**Solution**: Rust is not installed or not in PATH.
```powershell
# Install Rust
winget install Rustlang.Rustup

# Restart your terminal after installation
```

### "Failed to connect to Redis"

**Solution**: Redis is not running.
```powershell
# If using Docker
docker start redis

# If using native Redis
redis-server
```

### Compilation Errors

**Solution**: Update Rust to latest stable.
```powershell
rustup update stable
cargo clean
cargo build --workspace
```

### "Private key error" in Live Mode

**Solution**: You're trying to run in live mode without setting credentials.
```toml
# In config.toml, keep it in paper mode
[execution]
mode = "paper"  # NOT "live"!
```

## Next Steps

After successful paper trading:

1. **Monitor for 7+ days** to ensure stability
2. **Review trade logs** to verify edge calculation accuracy
3. **Implement real Polymarket signing** (see `polymarket.rs`)
4. **Reverse-engineer sportsbook APIs** (see `sportsbooks.rs`)
5. **Start with $50-100** real capital for initial testing

## Project Directory

The project is located at:
```
C:\Users\Kabir\.gemini\antigravity\scratch\polymarket-hfa\
```

**Recommended**: Set this as your active workspace in your IDE (VSCode, CLion, etc.).

## Additional Resources

- [Rust Documentation](https://doc.rust-lang.org/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Polymarket CLOB Docs](https://docs.polymarket.com/)
- [Kelly Criterion Explained](https://en.wikipedia.org/wiki/Kelly_criterion)
