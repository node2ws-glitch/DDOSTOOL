# DDOSTOOL — VelocityGuard Diagnostics

A Windows-friendly Rust diagnostics starter for an operator-owned Minecraft Java network using Velocity + Paper.

> **Scope:** This repository provides low-rate TCP reachability monitoring and latency logging. It is not a DDoS tool, packet flooder, botnet, spoofing tool, or denial-of-service simulator. It does not generate high-volume traffic or create fake Minecraft players.

## Configured target
- Host: `103.98.194.81`
- Velocity port: `25565`

The target is only a default configuration. Use this monitor only for systems you own or are explicitly authorized to test.

## Features
- One ordinary TCP connection probe per configured interval (minimum 500 ms).
- Connection success/failure and connect latency.
- JSON Lines event log.
- Fixed-duration run and graceful Ctrl+C shutdown.
- Windows-compatible Rust CLI.

**Limitations:** A TCP connect probe confirms that a port accepts a connection. It does not measure Minecraft player capacity, Velocity throughput under load, DDoS resilience, or Paper TPS/MSPT.

## Requirements
- Rust stable: https://rustup.rs/
- Windows 10/11, PowerShell

## Run
```powershell
cargo run -- --host 103.98.194.81 --port 25565 --duration-secs 60
```

Optional settings:
```powershell
cargo run -- --host 103.98.194.81 --port 25565 --duration-secs 300 --interval-ms 2000 --timeout-ms 1500 --output velocityguard.jsonl
```

The interval must be at least 500 ms. Do not reduce it to create traffic.

## Build Windows executable
```powershell
cargo build --release
```

Executable:
`target\\release\\velocityguard.exe`

## Next safe milestones
1. Tauri + React desktop dashboard.
2. Authenticated Velocity and Paper telemetry integrations.
3. Private staging-only player-load test integration using legitimate authenticated clients and provider-approved limits.
4. Hard stop controls and HTML/JSON reports.

## Hosting-provider coordination
Before any load test beyond low-rate health checks, obtain written approval from your hosting provider, agree on a test window and traffic ceiling, and use a staging endpoint where possible.
