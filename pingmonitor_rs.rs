// pingmonitor_rs.rs — Ping Monitor с графиками на Rust

use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::io::{self, Write};
use regex::Regex;
use termion::{clear, cursor, color, style};

const HOST: &str = "8.8.8.8";
const INTERVAL: u64 = 1;
const MAX_POINTS: usize = 60;

struct Stats {
    min: f64,
    max: f64,
    avg: f64,
    loss: f64,
}

fn ping() -> Option<f64> {
    let output = Command::new("ping")
        .arg("-c")
        .arg("1")
        .arg(HOST)
        .output()
        .ok()?;
    let out = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"time[=<](\d+\.?\d*)\s*ms").unwrap();
    if let Some(cap) = re.captures(&out) {
        if let Ok(val) = cap[1].parse::<f64>() {
            return Some(val);
        }
    }
    None
}

fn update_stats(pings: &[f64]) -> Stats {
    let vals: Vec<f64> = pings.iter().filter(|&&p| p > 0.0).cloned().collect();
    if vals.is_empty() {
        return Stats { min: 0.0, max: 0.0, avg: 0.0, loss: 0.0 };
    }
    let min = *vals.iter().min().unwrap();
    let max = *vals.iter().max().unwrap();
    let avg = vals.iter().sum::<f64>() / vals.len() as f64;
    let loss = (1.0 - vals.len() as f64 / pings.len() as f64) * 100.0;
    Stats { min, max, avg, loss }
}

fn draw_graph(pings: &[f64], stats: &Stats) {
    print!("{}{}", clear::All, cursor::Goto(1, 1));
    println!("🌐 Ping Monitor Pro — Rust Edition");
    println!("Хост: {}  |  Интервал: {}с", HOST, INTERVAL);
    println!("Статистика: мин={:.1}ms  макс={:.1}ms  сред={:.1}ms  потерь={:.1}%",
             stats.min, stats.max, stats.avg, stats.loss);
    println!("\nГрафик задержки (последние 60 сек):");
    if pings.is_empty() {
        return;
    }
    let max_ping = stats.max;
    let max_ping = if max_ping == 0.0 { 1.0 } else { max_ping };
    let height = 10;
    for level in (1..=height).rev() {
        let threshold = max_ping * level as f64 / height as f64;
        print!("{:3.0}ms ", threshold);
        for i in 0..pings.len().min(60) {
            if pings[i] >= threshold {
                print!("█");
            } else {
                print!(" ");
            }
        }
        println!();
    }
    print!("     ");
    for i in 0..pings.len().min(60) {
        print!("{}", i % 10);
    }
    println!();
    io::stdout().flush().unwrap();
}

fn main() {
    let pings = Arc::new(Mutex::new(Vec::with_capacity(MAX_POINTS)));
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, std::sync::atomic::Ordering::SeqCst);
        println!("\nВыход...");
    }).expect("Error setting Ctrl-C handler");

    println!("Нажмите Ctrl+C для выхода.");
    let mut interval = tokio::time::interval(Duration::from_secs(INTERVAL));
    loop {
        interval.tick().await;
        if !running.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        let p = ping();
        {
            let mut guard = pings.lock().unwrap();
            guard.push(p.unwrap_or(-1.0));
            if guard.len() > MAX_POINTS {
                guard.remove(0);
            }
        }
        let stats = {
            let guard = pings.lock().unwrap();
            update_stats(&guard)
        };
        let guard = pings.lock().unwrap();
        draw_graph(&guard, &stats);
    }
}
