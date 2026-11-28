use chrono::{DateTime, Utc};
use clap::Parser;
use serde::Serialize;
use std::{
    fs::OpenOptions,
    io::Write,
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Parser, Debug)]
#[command(name = "velocityguard", version, about = "Low-rate TCP health monitor for a Minecraft proxy")]
struct Args {
    /// Proxy hostname or IP address
    #[arg(long, default_value = "103.98.194.81")]
    host: String,

    /// Velocity listening port
    #[arg(long, default_value_t = 25565)]
    port: u16,

    /// Total monitoring duration in seconds
    #[arg(long, default_value_t = 60)]
    duration_secs: u64,

    /// Time between probes; values below 500 ms are rejected
    #[arg(long, default_value_t = 1000)]
    interval_ms: u64,

    /// TCP connection timeout
    #[arg(long, default_value_t = 1500)]
    timeout_ms: u64,

    /// JSON Lines output file
    #[arg(long, default_value = "velocityguard.jsonl")]
    output: PathBuf,
}

#[derive(Serialize)]
struct Event {
    timestamp: DateTime<Utc>,
    target: String,
    status: &'static str,
    latency_ms: Option<f64>,
    error: Option<String>,
}

fn resolve_target(host: &str, port: u16) -> Result<SocketAddr, String> {
    (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("DNS resolution failed: {e}"))?
        .next()
        .ok_or_else(|| "No target address resolved".to_string())
}

fn main() {
    let args = Args::parse();

    if args.duration_secs == 0 || args.interval_ms < 500 || args.timeout_ms == 0 {
        eprintln!("Invalid settings: duration/timeout must be positive and interval must be at least 500 ms.");
        std::process::exit(2);
    }

    let target = match resolve_target(&args.host, args.port) {
        Ok(addr) => addr,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };

    println!("DDOSTOOL / VelocityGuard diagnostics");
    println!("Target: {target}");
    println!("Duration: {} seconds | Probe interval: {} ms", args.duration_secs, args.interval_ms);
    println!("Safety: one ordinary TCP connect attempt per interval; this is not a load or DDoS test.");
    println!("Output: {}", args.output.display());

    let running = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&running);
    if let Err(err) = ctrlc::set_handler(move || flag.store(false, Ordering::SeqCst)) {
        eprintln!("Could not install Ctrl+C handler: {err}");
        std::process::exit(2);
    }

    let mut output = match OpenOptions::new().create(true).append(true).open(&args.output) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("Could not open output file: {err}");
            std::process::exit(2);
        }
    };

    let started = Instant::now();
    let total = Duration::from_secs(args.duration_secs);
    let interval = Duration::from_millis(args.interval_ms);
    let timeout = Duration::from_millis(args.timeout_ms);
    let mut probes = 0_u64;
    let mut successes = 0_u64;
    let mut latency_sum = 0.0_f64;

    while running.load(Ordering::SeqCst) && started.elapsed() < total {
        let probe_start = Instant::now();
        let result = TcpStream::connect_timeout(&target, timeout);
        let (status, latency, error) = match result {
            Ok(stream) => {
                let ms = probe_start.elapsed().as_secs_f64() * 1000.0;
                drop(stream);
                ("reachable", Some(ms), None)
            }
            Err(err) => ("unreachable", None, Some(err.to_string())),
        };

        probes += 1;
        if let Some(ms) = latency {
            successes += 1;
            latency_sum += ms;
        }

        let event = Event {
            timestamp: Utc::now(),
            target: target.to_string(),
            status,
            latency_ms: latency,
            error,
        };

        if let Ok(line) = serde_json::to_string(&event) {
            if let Err(err) = writeln!(output, "{line}") {
                eprintln!("Log write failed: {err}");
                break;
            }
            let _ = output.flush();
        }

        match latency {
            Some(ms) => println!("[OK] {target} TCP connect: {ms:.1} ms"),
            None => println!("[FAIL] {target}: {}", event.error.as_deref().unwrap_or("unknown error")),
        }

        let remaining = interval.saturating_sub(probe_start.elapsed());
        if !remaining.is_zero() {
            thread::sleep(remaining);
        }
    }

    let avg = if successes > 0 { latency_sum / successes as f64 } else { 0.0 };
    let success_rate = if probes > 0 { successes as f64 * 100.0 / probes as f64 } else { 0.0 };

    println!("\n--- Summary ---");
    println!("Probes: {probes}");
    println!("Successful: {successes}");
    println!("Success rate: {success_rate:.1}%");
    if successes > 0 {
        println!("Average TCP connect latency: {avg:.1} ms");
    }
    println!("Log saved to: {}", args.output.display());
}
