# DDOSTOOL — VelocityGuard Diagnostics

DDOSTOOL is a Windows-first Rust + Tauri desktop dashboard for responsible monitoring of an operator-owned Minecraft Java network using Velocity + Paper.

> **Safety scope:** the app performs one ordinary TCP connection probe per interval (minimum 1 second). It is not a DDoS tool, packet flooder, botnet, spoofing tool, denial-of-service simulator, or fake-player generator.

## Current features
- Tauri 2 + React + TypeScript desktop dashboard.
- Default target: `103.98.194.81:25565` (edit it in the dashboard).
- Start/stop controls and recent probe history.
- TCP reachability, connection latency, success rate, and average latency.
- Minimum 1,000 ms interval; interval range is 1,000–60,000 ms.
- Rust backend resolves the target and applies a bounded connection timeout.
- Existing Rust CLI remains available for JSONL logging and fixed-duration checks.

**Important limitation:** a successful TCP connect only confirms that the port accepts a connection. It does not measure Minecraft player capacity, Velocity throughput under load, DDoS resilience, or Paper TPS/MSPT.

## Requirements
- Rust stable: https://rustup.rs/
- Node.js 20+ and npm
- Windows 10/11
- Microsoft C++ Build Tools and WebView2 Runtime (Tauri Windows prerequisites)

## Run the desktop app in development
From the repository root:

```powershell
npm install
npm run tauri dev
```

## Build the Windows installer
```powershell
npm install
npm run tauri build
```

The installer and executable bundles are produced under `src-tauri/target/release/bundle/`.

## Run the Rust CLI
```powershell
cargo run -- --host 103.98.194.81 --port 25565 --duration-secs 60
```

Optional CLI settings:

```powershell
cargo run -- --host 103.98.194.81 --port 25565 --duration-secs 300 --interval-ms 2000 --timeout-ms 1500 --output velocityguard.jsonl
```

The CLI interval must be at least 500 ms. The desktop dashboard uses a stricter 1-second minimum.

## Roadmap
1. **Desktop dashboard:** initial monitoring UI and safe TCP probe backend (implemented).
2. Authenticated Velocity and Paper telemetry integrations.
3. Private staging-only player-load testing using legitimate authenticated clients and provider-approved limits.
4. Hard stop controls, test run audit trail, and HTML/JSON reports.
5. Signed Windows releases and automatic update flow.

## Hosting-provider coordination
Before any load test beyond low-rate health checks, obtain written approval from your hosting provider, agree on a test window and traffic ceiling, and use a staging endpoint where possible. Any future player-load feature must use legitimate authenticated sessions, explicit allowlisting, gradual ramp-up, and automatic stop thresholds.
