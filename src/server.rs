//! TCP accept loop and the 20 Hz arena loop.
use crate::{arena, config::Config, net};
use std::{
    io,
    net::TcpListener,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::sync_channel,
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
pub fn run(config: Config) -> io::Result<()> {
    let Config {
        addr,
        playlist,
        max,
        stats,
        peer,
        is_hub,
        rp_url,
        rp_sha1,
    } = config;
    let listener = TcpListener::bind(addr)?;
    let (tx, rx) = sync_channel(256);
    let online = Arc::new(AtomicUsize::new(0));
    let count = online.clone();
    let slots = Arc::new(AtomicUsize::new(0));
    thread::spawn(move || {
        let mut seq = 0i32;
        for s in listener.incoming().flatten() {
            if slots.fetch_add(1, Ordering::Relaxed) >= max + 8 {
                slots.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            let slots = slots.clone();
            let tx = tx.clone();
            let count = count.clone();
            seq = seq.wrapping_add(1);
            let id = seq;
            let rescue = slots.clone();
            if thread::Builder::new()
                .stack_size(192 * 1024)
                .spawn(move || {
                    let _ = net::connect(s, id, tx, &count, max);
                    slots.fetch_sub(1, Ordering::Relaxed);
                })
                .is_err()
            {
                rescue.fetch_sub(1, Ordering::Relaxed);
            }
        }
    });
    println!(
        "Myosotis Java 26.3 · {addr} · role={} · peer={:?} · {} trò · {max} chỗ",
        if is_hub { "hub" } else { "arena" },
        peer,
        playlist.len()
    );
    let mut arena = arena::Arena::new(
        max,
        playlist,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64,
        peer,
        rp_url.map(|url| (url, rp_sha1)),
        is_hub,
    );
    let base = Instant::now();
    let mut next = base;
    let mut last = None;
    let mut sample = base;
    let mut gaps = Vec::with_capacity(210);
    loop {
        let now = Instant::now();
        for event in rx.try_iter().take(256) {
            arena.event(event)
        }
        arena.tick(now.duration_since(base).as_millis() as u64);
        online.store(arena.online(), Ordering::Relaxed);
        if stats {
            if let Some(previous) = last {
                gaps.push(now.duration_since(previous).as_micros());
            }
            if now.duration_since(sample) >= Duration::from_secs(10) {
                gaps.sort_unstable();
                println!(
                    "online={} TPS={:.2} p95_gap_ms={:.1} max_gap_ms={:.1}",
                    arena.online(),
                    gaps.len() as f64 / now.duration_since(sample).as_secs_f64(),
                    gaps[(gaps.len() * 95).div_ceil(100) - 1] as f64 / 1000.,
                    gaps[gaps.len() - 1] as f64 / 1000.
                );
                gaps.clear();
                sample = now
            }
        }
        last = Some(now);
        next += Duration::from_millis(50);
        if next < Instant::now() {
            next = Instant::now()
        }
        thread::sleep(next.saturating_duration_since(Instant::now()));
    }
}
