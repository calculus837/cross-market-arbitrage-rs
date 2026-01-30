# Oracle Cloud Free Tier Setup Guide for HFA System

Complete step-by-step guide to set up a free VPS for your High-Frequency Arbitrage system.

---

## Overview

**What You'll Get (FREE Forever)**:
- 4 ARM CPU cores (Ampere A1)
- 24GB RAM total (we'll use 6GB for HFA)
- 200GB storage
- No time limit, truly free

**Estimated Setup Time**: 30-45 minutes

---

## Step 1: Create Oracle Cloud Account

### 1.1 Sign Up

1. Go to: https://www.oracle.com/cloud/free/
2. Click **"Start for free"**
3. Fill in your details:
   - **Country**: Select your country
   - **Name**: Your full name
   - **Email**: Use a valid email (you'll need to verify)
   - **Password**: Create strong password

4. Click **"Verify my email"**
5. Check your email and click the verification link

### 1.2 Complete Account Setup

1. **Choose your cloud region** (IMPORTANT):
   - For best latency to Polygon (via Alchemy/Infura), choose:
     - **US East (Ashburn)** - Best for North America
     - **UK South (London)** - Best for Europe
     - **Germany Central (Frankfurt)** - Good for Europe
   - ⚠️ **You cannot change region later!**

2. **Enter mobile number** for verification:
   - Receive SMS code
   - Enter code to verify

3. **Add payment method** (Required but won't charge):
   - Enter credit/debit card details
   - Oracle verifies with $1 charge (immediately refunded)
   - ✅ **You will NOT be charged** as long as you use Free Tier resources

4. **Review and complete**:
   - Accept terms and conditions
   - Click **"Start my free trial"**

5. Wait 2-5 minutes for account provisioning

---

## Step 2: Create SSH Key Pair (On Your Windows Machine)

### 2.1 Generate SSH Keys

Open PowerShell and run:

```powershell
# Create .ssh directory if it doesn't exist
mkdir $env:USERPROFILE\.ssh -ErrorAction SilentlyContinue

# Generate SSH key pair
ssh-keygen -t rsa -b 4096 -f $env:USERPROFILE\.ssh\oracle_hfa_key

# When prompted:
# - Press Enter for default file location
# - Enter passphrase (optional but recommended)
# - Enter passphrase again to confirm
```

**Output**:
- Private key: `C:\Users\YourName\.ssh\oracle_hfa_key`
- Public key: `C:\Users\YourName\.ssh\oracle_hfa_key.pub`

### 2.2 Copy Public Key

```powershell
# Display public key (you'll paste this into Oracle Cloud)
Get-Content $env:USERPROFILE\.ssh\oracle_hfa_key.pub | Set-Clipboard

# Output should look like:
# ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAACAQ... your_email@example.com
```

The public key is now in your clipboard.

---

## Step 3: Create Always Free VM Instance

### 3.1 Navigate to Compute Instances

1. **Log in** to Oracle Cloud Console: https://cloud.oracle.com/
2. Click **☰ (hamburger menu)** → **Compute** → **Instances**
3. Click **"Create Instance"**

### 3.2 Configure Instance (IMPORTANT: Follow exactly for Free Tier)

**Name**:
```
hfa-production
```

**Placement**:
- Keep default (should be your chosen region)

**Image and Shape**:

1. **Image**: 
   - Click **"Edit"** next to Image
   - Click **"Change Image"**
   - Select **"Canonical Ubuntu"**
   - Version: **22.04 (latest)**
   - Image build: **Minimal** (smaller, faster)
   - Click **"Select Image"**

2. **Shape**:
   - Click **"Edit"** next to Shape
   - Click **"Change Shape"**
   - Select shape series: **"Ampere"** (ARM-based)
   - Select shape: **"VM.Standard.A1.Flex"**
   - **IMPORTANT - Configure resources**:
     - **OCPU count**: 2 (or up to 4 if you want)
     - **Memory (GB)**: 12 (or 6 if using 2 OCPUs)
     - ✅ Ensure "Always Free-eligible" badge appears
   - Click **"Select Shape"**

**Networking**:
- Keep default VCN (Virtual Cloud Network) - auto-created
- Subnet: Default subnet
- **Public IPv4 address**: ✅ **Auto-assign public IPv4 address** (CHECKED)

**Add SSH Keys**:
1. Select **"Paste public keys"**
2. **Paste the public key** from your clipboard (Step 2.2)
3. Should start with `ssh-rsa AAAA...`

**Boot Volume**:
- Size: **50 GB** (default is fine, can increase to 200GB if needed)
- Keep other defaults

### 3.3 Create Instance

1. Review settings:
   - ✅ Shape: VM.Standard.A1.Flex (ARM)
   - ✅ "Always Free" badge visible
   - ✅ Ubuntu 22.04
   - ✅ Public IP: Assigned
   - ✅ SSH key: Added

2. Click **"Create"**

3. **Wait 2-5 minutes** for provisioning
   - Status will change from "Provisioning" → "Running"

4. **Note down the Public IP address** (you'll need this):
   - Example: `132.226.xxx.xxx`

---

## Step 4: Configure Firewall (Security List)

### 4.1 Open Required Ports

1. On the instance details page, scroll to **"Instance Details"**
2. Under **"Primary VNIC"**, click the **Subnet** link (e.g., "subnet-xxx")
3. Click **"Default Security List for vcn-xxx"**
4. Click **"Add Ingress Rules"**

**Add these rules one by one**:

**Rule 1: SSH (Port 22)**
- Already exists by default
- If not: Source CIDR: `0.0.0.0/0`, Destination Port: `22`, Protocol: TCP

**Rule 2: Metrics Endpoint (Port 9090)** - for Prometheus
- Source CIDR: `0.0.0.0/0`
- IP Protocol: TCP
- Destination Port Range: `9090`
- Description: `Prometheus metrics`
- Click **"Add Ingress Rules"**

**Rule 3: Grafana (Port 3000)** - Optional, for dashboards
- Source CIDR: `0.0.0.0/0`
- IP Protocol: TCP
- Destination Port Range: `3000`
- Description: `Grafana dashboard`
- Click **"Add Ingress Rules"**

---

## Step 5: Connect to Your VM

### 5.1 Test SSH Connection

Open PowerShell:

```powershell
# Replace <PUBLIC_IP> with your instance's public IP
ssh -i $env:USERPROFILE\.ssh\oracle_hfa_key ubuntu@<PUBLIC_IP>

# Example:
# ssh -i C:\Users\Kabir\.ssh\oracle_hfa_key ubuntu@132.226.xxx.xxx
```

**First Connection**:
- Prompt: "The authenticity of host cannot be established... Are you sure?"
- Type: `yes` and press Enter

**Expected Output**:
```
Welcome to Ubuntu 22.04.x LTS (GNU/Linux 5.15.x-xxx aarch64)
...
ubuntu@hfa-production:~$
```

✅ **You're now connected to your free VPS!**

---

## Step 6: Initial Server Setup

### 6.1 Update System

```bash
# Update package list
sudo apt update

# Upgrade installed packages
sudo apt upgrade -y

# This may take 5-10 minutes
```

### 6.2 Configure Firewall (UFW)

```bash
# Allow SSH (important - do this first!)
sudo ufw allow 22/tcp

# Allow metrics endpoint
sudo ufw allow 9090/tcp

# Allow Grafana (optional)
sudo ufw allow 3000/tcp

# Enable firewall
sudo ufw --force enable

# Verify
sudo ufw status
```

**Expected Output**:
```
Status: active

To                         Action      From
--                         ------      ----
22/tcp                     ALLOW       Anywhere
9090/tcp                   ALLOW       Anywhere
```

### 6.3 Install Essential Packages

```bash
# Install build tools and utilities
sudo apt install -y \
  build-essential \
  git \
  curl \
  wget \
  htop \
  vim \
  net-tools

# This takes 2-3 minutes
```

---

## Step 7: Install Rust (for ARM64)

```bash
# Download and install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# When prompted, select:
# 1) Proceed with installation (default)

# Source the environment
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version

# Expected output:
# rustc 1.7x.x (xxx 2024-xx-xx)
# cargo 1.7x.x (xxx 2024-xx-xx)
```

---

## Step 8: Install Redis

```bash
# Install Redis server
sudo apt install -y redis-server

# Enable Redis to start on boot
sudo systemctl enable redis-server

# Start Redis
sudo systemctl start redis-server

# Verify Redis is running
sudo systemctl status redis-server

# Test Redis connection
redis-cli ping
# Should output: PONG
```

---

## Step 9: Clone and Build HFA System

### 9.1 Clone Repository

```bash
# Create projects directory
mkdir -p ~/projects
cd ~/projects

# Clone your HFA repository
# Option 1: If repo is on GitHub
git clone https://github.com/yourusername/polymarket-hfa.git

# Option 2: If repo is local (upload from your Windows machine)
# See Step 9.2 for upload instructions

cd polymarket-hfa
```

### 9.2 Upload from Local Machine (Alternative to Git)

If you haven't pushed to GitHub yet, upload from your Windows machine:

**On Windows (PowerShell)**:
```powershell
# Navigate to your local project
cd C:\Users\Kabir\.gemini\antigravity\scratch\polymarket-hfa

# Use SCP to upload to Oracle Cloud
scp -i $env:USERPROFILE\.ssh\oracle_hfa_key -r . ubuntu@<PUBLIC_IP>:~/projects/polymarket-hfa

# This may take a few minutes depending on file size
```

### 9.3 Build the Project

**On the VPS**:

```bash
cd ~/projects/polymarket-hfa

# Build in release mode (optimized for production)
cargo build --release

# This will take 5-10 minutes on first build (compiling for ARM)
# Subsequent builds are faster (~1-2 minutes)
```

**Expected Output**:
```
   Compiling hfa-core v0.1.0
   Compiling hfa-ingestion v0.1.0
   Compiling hfa-strategy v0.1.0
   Compiling hfa-execution v0.1.0
   Compiling hfa-daemon v0.1.0
    Finished release [optimized] target(s) in 8m 23s
```

---

## Step 10: Configure Environment

### 10.1 Create .env File

```bash
cd ~/projects/polymarket-hfa

# Create environment file
nano .env
```

**Paste this template** (replace placeholders):

```env
# Blockchain
POLYGON_RPC_URL=https://polygon-mainnet.g.alchemy.com/v2/YOUR_ALCHEMY_KEY
PRIVATE_KEY=YOUR_PRIVATE_KEY_HERE

# Sportsbooks
SPORTYBET_BASE_URL=https://www.sportybet.com
BET9JA_BASE_URL=https://www.bet9ja.com

# Monitoring
TELEGRAM_BOT_TOKEN=YOUR_BOT_TOKEN
TELEGRAM_CHAT_ID=YOUR_CHAT_ID

# Redis
REDIS_URL=redis://localhost:6379

# Mode (start with paper for testing)
EXECUTION_MODE=paper
```

**Save and exit**:
- Press `Ctrl+X`
- Press `Y` to confirm
- Press `Enter` to save

### 10.2 Secure the .env File

```bash
# Restrict permissions (only you can read)
chmod 600 .env

# Verify
ls -la .env
# Should show: -rw------- 1 ubuntu ubuntu
```

---

## Step 11: Test Run

### 11.1 Run in Paper Mode

```bash
cd ~/projects/polymarket-hfa

# Run the daemon
./target/release/hfa-daemon
```

**Expected Output**:
```
🚀 Starting High-Frequency Arbitrage System
================================================
✓ Configuration loaded
✓ Arbitrage detector initialized
✓ Risk manager initialized
  Initial balance: USDC $1000, Naira ₦500000
📡 Starting Polymarket WebSocket listener...
📡 Starting sportsbook aggregators...
```

**Let it run for 30 seconds** to verify everything works.

**Stop the daemon**:
- Press `Ctrl+C`

---

## Step 12: Set Up as Systemd Service (Auto-Start)

### 12.1 Create Service File

```bash
# Create systemd service
sudo nano /etc/systemd/system/hfa.service
```

**Paste this**:

```ini
[Unit]
Description=High-Frequency Arbitrage System
After=network.target redis-server.service

[Service]
Type=simple
User=ubuntu
WorkingDirectory=/home/ubuntu/projects/polymarket-hfa
Environment="PATH=/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin"
EnvironmentFile=/home/ubuntu/projects/polymarket-hfa/.env
ExecStart=/home/ubuntu/projects/polymarket-hfa/target/release/hfa-daemon
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

**Save**: `Ctrl+X`, `Y`, `Enter`

### 12.2 Enable and Start Service

```bash
# Reload systemd
sudo systemctl daemon-reload

# Enable service (start on boot)
sudo systemctl enable hfa

# Start service
sudo systemctl start hfa

# Check status
sudo systemctl status hfa
```

**Expected Output**:
```
● hfa.service - High-Frequency Arbitrage System
     Loaded: loaded (/etc/systemd/system/hfa.service; enabled)
     Active: active (running) since ...
```

### 12.3 View Logs

```bash
# Follow logs in real-time
sudo journalctl -u hfa -f

# View last 100 lines
sudo journalctl -u hfa -n 100

# Exit log view: Ctrl+C
```

---

## Step 13: Install Docker (for Monitoring)

```bash
# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Add ubuntu user to docker group
sudo usermod -aG docker ubuntu

# Log out and back in for group changes
exit
# SSH back in
ssh -i $env:USERPROFILE\.ssh\oracle_hfa_key ubuntu@<PUBLIC_IP>

# Verify Docker works
docker --version
```

---

## Step 14: Set Up Monitoring (Optional)

### 14.1 Create docker-compose.yml

```bash
cd ~/projects/polymarket-hfa

# Create docker compose file
nano docker-compose.yml
```

**Paste**:

```yaml
version: '3.8'

services:
  prometheus:
    image: prom/prometheus:latest
    container_name: prometheus
    ports:
      - "9091:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - prometheus-data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'

  grafana:
    image: grafana/grafana:latest
    container_name: grafana
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    volumes:
      - grafana-data:/var/lib/grafana

volumes:
  prometheus-data:
  grafana-data:
```

### 14.2 Create prometheus.yml

```bash
nano prometheus.yml
```

**Paste**:

```yaml
global:
  scrape_interval: 15s

scrape_configs:
  - job_name: 'hfa'
    static_configs:
      - targets: ['localhost:9090']
```

### 14.3 Start Monitoring

```bash
# Start Prometheus + Grafana
docker-compose up -d

# Verify running
docker ps
```

**Access Grafana**:
- URL: `http://<PUBLIC_IP>:3000`
- Username: `admin`
- Password: `admin`

---

## Step 15: Final Verification Checklist

```bash
# 1. Check HFA service is running
sudo systemctl status hfa

# 2. Check Redis is running
sudo systemctl status redis-server

# 3. Check Docker containers (if using monitoring)
docker ps

# 4. View live logs
sudo journalctl -u hfa -f --since "5 minutes ago"

# 5. Test Redis connection
redis-cli ping

# 6. Check disk space
df -h

# 7. Check memory usage
free -h
```

**Expected**:
- ✅ HFA: Active (running)
- ✅ Redis: Active (running)
- ✅ Disk usage: <20% of 50GB
- ✅ Memory: ~2-3GB used (plenty of headroom)

---

## Troubleshooting

### Issue 1: SSH Connection Refused

**Fix**:
```bash
# On Windows, verify SSH key permissions
icacls $env:USERPROFILE\.ssh\oracle_hfa_key /inheritance:r
icacls $env:USERPROFILE\.ssh\oracle_hfa_key /grant:r "$($env:USERNAME):(R)"
```

### Issue 2: Service Won't Start

**Check logs**:
```bash
sudo journalctl -u hfa -n 50 --no-pager
```

**Common fixes**:
- Verify .env file exists and has correct permissions
- Check Redis is running: `sudo systemctl status redis-server`
- Ensure binary is built: `ls -lh target/release/hfa-daemon`

### Issue 3: Out of Memory

**Check usage**:
```bash
free -h
htop  # Press q to exit
```

**Solution**: Stop unnecessary services or reduce VM memory allocation

---

## Security Best Practices

### Change Default Passwords

```bash
# Change ubuntu user password
sudo passwd ubuntu

# Use strong password (20+ characters)
```

### Install Fail2Ban

```bash
# Protects against brute-force attacks
sudo apt install -y fail2ban
sudo systemctl enable fail2ban
sudo systemctl start fail2ban
```

### Keep System Updated

```bash
# Run weekly
sudo apt update && sudo apt upgrade -y

# Or set up automatic updates
sudo apt install -y unattended-upgrades
sudo dpkg-reconfigure --priority=low unattended-upgrades
# Select "Yes"
```

---

## Cost Monitoring

**Verify you're staying in Free Tier**:

1. Go to Oracle Cloud Console
2. Click **☰ → Billing & Cost Management → Cost Analysis**
3. Verify "Always Free" resources show **$0.00**

**What to Watch**:
- ✅ VM: Standard.A1.Flex with ≤4 OCPU, ≤24GB RAM = Free
- ✅ Storage: ≤200GB = Free
- ✅ Network: 10TB/month outbound = Free
- ⚠️ **Avoid**: Creating x86/AMD instances (NOT free)

---

## Summary

**✅ You now have**:
- Free VPS (4 cores, 24GB RAM available, no time limit)
- Ubuntu 22.04 ARM64
- Rust development environment
- Redis database
- HFA system deployed and running
- Systemd service for auto-start
- Optional monitoring with Prometheus/Grafana

**Next Steps**:
1. Let it run in paper mode for 1-2 weeks to validate
2. Collect opportunity data
3. If ready, switch to live mode (Phase 8 implementation plan)

**Total Setup Time**: ~45 minutes  
**Monthly Cost**: $0 (forever)

---

**🎉 Congratulations! Your HFA system is now running on free cloud infrastructure!**
