//! Run every day/part and print a summary table.
//!
//!   cargo r all                 build + run everything
//!   cargo r all -- 5 6          only days 5 and 6
//!   cargo r all -- --bench      use median-of-many timing (slow)
//!   cargo r all -- last [FLAGS] run only the most recently edited part, with
//!                               full output; FLAGS go to that binary
//!                               (alias: `cargo last --submit`)
//!   cargo last --watch          rerun the last edited part on every save
//!
//! Sample checks also run under `cargo test` (one `aoc_sample` test per part).
//!
//! Each year crate has `[[bin]] name = "all" path = "../aoc/all.rs"`. It finds the `N_P` binaries
//! by reading the `name = "N_P"` lines of Cargo.toml.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
use std::time::SystemTime;

const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

struct Row {
    name: String,
    sample: String,
    sample_color: &'static str,
    answer: String,
    time: String,
    mem: String,
    ns: u128,
}

struct Bin {
    day: u32,
    part: u32,
    name: String,
    path: Option<String>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("last") {
        run_last(&args[1..]);
        return;
    }

    let mut bench = false;
    let mut days: Vec<u32> = Vec::new();
    for a in &args {
        match a.as_str() {
            "--bench" => bench = true,
            n => match n.parse() {
                Ok(d) => days.push(d),
                Err(_) => {
                    eprintln!("usage: all [--bench] [day ...]");
                    std::process::exit(2);
                }
            },
        }
    }

    let mut bins = find_bins();
    if !days.is_empty() {
        bins.retain(|b| days.contains(&b.day));
    }
    if bins.is_empty() {
        eprintln!("no N_P binaries found in Cargo.toml");
        std::process::exit(1);
    }

    eprintln!("{DIM}building (release)...{RESET}");
    let built = Command::new(cargo())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["build", "--release", "--quiet", "--bins"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !built {
        eprintln!("{RED}build failed{RESET}");
        std::process::exit(1);
    }

    let mut rows = Vec::new();
    for b in &bins {
        eprintln!("{DIM}running {}...{RESET}", b.name);
        rows.push(run_one(&b.name, bench));
    }
    print_table(&rows, bench);
}

/// Every `name = "N_P"` in Cargo.toml (with the `path = ...` line that follows), sorted.
fn find_bins() -> Vec<Bin> {
    let toml = std::fs::read_to_string(manifest_dir().join("Cargo.toml")).expect("read Cargo.toml");
    let value = |l: &str, key: &str| -> Option<String> {
        let rest = l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?;
        Some(rest.trim().trim_matches('"').to_string())
    };
    let mut out: Vec<Bin> = Vec::new();
    for l in toml.lines() {
        if let Some(name) = value(l, "name") {
            if let Some((d, p)) = name.split_once('_') {
                if let (Ok(day), Ok(part)) = (d.parse(), p.parse()) {
                    out.push(Bin {
                        day,
                        part,
                        name,
                        path: None,
                    });
                    continue;
                }
            }
            // a non-N_P bin (like `all`): make sure its path line is not attributed to the previous bin
            out.push(Bin {
                day: u32::MAX,
                part: 0,
                name: String::new(),
                path: None,
            });
        } else if let Some(path) = value(l, "path") {
            if let Some(last) = out.last_mut() {
                last.path = Some(manifest_dir().join(path).display().to_string());
            }
        }
    }
    out.retain(|b| b.day != u32::MAX);
    out.sort_by_key(|b| (b.day, b.part));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

/// Build and run the most recently edited part with its normal output.
fn run_last(extra: &[String]) {
    let bins = find_bins();
    let newest = bins
        .iter()
        .filter_map(|b| {
            let t = std::fs::metadata(b.path.as_ref()?).ok()?.modified().ok()?;
            Some((t, b))
        })
        .max_by_key(|(t, _): &(SystemTime, &Bin)| *t)
        .map(|(_, b)| b);
    let Some(bin) = newest else {
        eprintln!("{RED}no N_P binaries with a path in Cargo.toml{RESET}");
        std::process::exit(1);
    };
    eprintln!("{DIM}last edited: {}{RESET}", bin.name);
    let built = Command::new(cargo())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["build", "--release", "--quiet", "--bin", &bin.name])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !built {
        std::process::exit(1);
    }
    let status = Command::new(bin_dir().join(&bin.name))
        .args(extra)
        .status()
        .expect("run binary");
    std::process::exit(status.code().unwrap_or(1));
}

fn run_one(name: &str, bench: bool) -> Row {
    let mut cmd = Command::new(bin_dir().join(name));
    cmd.arg("--machine")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    if bench {
        cmd.arg("--bench");
    }
    let mut row = Row {
        name: name.to_string(),
        sample: "?".into(),
        sample_color: YELLOW,
        answer: "-".into(),
        time: "-".into(),
        mem: "-".into(),
        ns: 0,
    };
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) => {
            row.sample = format!("cannot run: {e}");
            row.sample_color = RED;
            return row;
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let Some(line) = stdout.lines().rev().find(|l| l.starts_with("AOC_RESULT\t")) else {
        row.sample = "crashed".into();
        row.sample_color = RED;
        return row;
    };
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != 6 {
        row.sample = "bad output".into();
        row.sample_color = RED;
        return row;
    }
    let (status, sample_ans, ans, ns, mem) = (f[1], f[2], f[3], f[4], f[5]);
    (row.sample, row.sample_color) = match status {
        "pass" => (format!("ok {sample_ans}"), GREEN),
        "fail" => (format!("FAIL got {sample_ans}"), RED),
        "panic" => ("sample panicked".into(), RED),
        "error" => ("sample error".into(), RED),
        _ => ("no sample".into(), YELLOW),
    };
    if ans == "panic" {
        row.answer = "panicked".into();
    } else {
        row.answer = ans.to_string();
    }
    if let (Ok(ns), Ok(mem)) = (ns.parse::<u128>(), mem.parse::<usize>()) {
        if ans != "-" {
            row.ns = ns;
            row.time = format!("{:.2?}", Duration::from_nanos(ns as u64));
            row.mem = format_mem(mem);
        }
    }
    row
}

fn print_table(rows: &[Row], bench: bool) {
    let head = [
        "Part",
        "Sample",
        "Answer",
        if bench { "Time (median)" } else { "Time" },
        "Mem (peak)",
    ];
    let cells: Vec<[&str; 5]> = rows
        .iter()
        .map(|r| {
            [
                &r.name[..],
                &r.sample[..],
                &r.answer[..],
                &r.time[..],
                &r.mem[..],
            ]
        })
        .collect();
    let mut w = head.map(|h| h.chars().count());
    for c in &cells {
        for i in 0..5 {
            w[i] = w[i].max(c[i].chars().count());
        }
    }
    let pad = |s: &str, i: usize| format!("{s:<width$}", width = w[i]);
    let right = |s: &str, i: usize| format!("{s:>width$}", width = w[i]);

    println!();
    println!(
        "{BOLD}{}  {}  {}  {}  {}{RESET}",
        pad(head[0], 0),
        pad(head[1], 1),
        pad(head[2], 2),
        right(head[3], 3),
        right(head[4], 4)
    );
    println!("{}", "-".repeat(w.iter().sum::<usize>() + 8));
    for (r, c) in rows.iter().zip(&cells) {
        println!(
            "{}  {}{}{RESET}  {}  {}  {}",
            pad(c[0], 0),
            r.sample_color,
            pad(c[1], 1),
            pad(c[2], 2),
            right(c[3], 3),
            right(c[4], 4)
        );
    }
    let total: u128 = rows.iter().map(|r| r.ns).sum();
    println!("{}", "-".repeat(w.iter().sum::<usize>() + 8));
    println!(
        "{BOLD}{} parts, total {:.2?}{RESET}",
        rows.len(),
        Duration::from_nanos(total as u64)
    );
}

fn format_mem(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// This year's crate dir (the `all` bin is built once per year crate).
fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The day binaries are built next to this one.
fn bin_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.parent()?.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())
}
