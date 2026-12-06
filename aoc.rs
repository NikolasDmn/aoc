use memory_stats::memory_stats;
use std::fmt::Debug;
use std::hint::black_box;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// Colors
pub const GREEN: &str = "\x1b[32m";
pub const RED: &str = "\x1b[31m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const BOLD: &str = "\x1b[1m";
pub const ITALIC: &str = "\x1b[3m";
pub const RESET: &str = "\x1b[0m";

const LINE: &str = "----------------------------------";

// ---------------------------------------------------------------------------
// Debug output: `aoc::debug!(...)` prints on the sample run (or with
// `--verbose`), and stays silent on the real input and in benchmarks.
// ---------------------------------------------------------------------------
static VERBOSE: AtomicBool = AtomicBool::new(false);

pub fn verbose() -> bool {
    VERBOSE.load(Ordering::Relaxed)
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::verbose() {
            println!($($arg)*);
        }
    };
}

// ---------------------------------------------------------------------------
// Opt-in `Kind`: `fn solve(input: &str) -> T` and
// `fn solve(input: &str, kind: Kind) -> T` both work with `solution!`.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sample,
    Real,
}

pub struct Plain;
pub struct WithKind;

pub trait Solve<T, M> {
    fn call(&self, input: &str, kind: Kind) -> T;
}

impl<T, F: Fn(&str) -> T> Solve<T, Plain> for F {
    fn call(&self, input: &str, _: Kind) -> T {
        self(input)
    }
}

impl<T, F: Fn(&str, Kind) -> T> Solve<T, WithKind> for F {
    fn call(&self, input: &str, kind: Kind) -> T {
        self(input, kind)
    }
}

// ---------------------------------------------------------------------------
// Macro
// ---------------------------------------------------------------------------
#[macro_export]
macro_rules! solution {
    ($expected:expr, $solve:ident) => {
        $crate::solution!($expected, $solve, "sample.txt");
    };
    ($expected:expr, $solve:ident, $sample:literal) => {
        fn main() {
            // Sample is read at runtime so a missing file only warns.
            let sample = $crate::read_adjacent(file!(), env!("CARGO_MANIFEST_DIR"), $sample);
            let input = include_str!("input.txt");
            $crate::run($solve, $expected, sample, input);
        }
    };
}

/// Read `name` from the directory of the source file `file` (`file!()`).
pub fn read_adjacent(file: &str, manifest_dir: &str, name: &str) -> Result<String, String> {
    let dir = Path::new(file).parent().unwrap_or(Path::new("."));
    let candidates = [Path::new(manifest_dir).join(dir).join(name), dir.join(name)];
    for p in &candidates {
        if let Ok(s) = std::fs::read_to_string(p) {
            return Ok(s);
        }
    }
    let tried: Vec<String> = candidates.iter().map(|p| p.display().to_string()).collect();
    Err(format!("tried {}", tried.join(", ")))
}

// ---------------------------------------------------------------------------
// CLI: cargo run --release --bin partN -- [--sample] [--bench] [--verbose]
// ---------------------------------------------------------------------------
#[derive(Default)]
struct Opts {
    sample_only: bool,
    bench: bool,
    verbose: bool,
}

fn parse_opts() -> Opts {
    let mut o = Opts::default();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--sample" => o.sample_only = true,
            "--bench" => o.bench = true,
            "--verbose" | "-v" => o.verbose = true,
            other => eprintln!("{YELLOW}⚠️  unknown flag: {other}{RESET}"),
        }
    }
    o
}

fn timed<R>(f: impl FnOnce() -> R) -> (std::thread::Result<R>, Duration) {
    let start = Instant::now();
    let r = catch_unwind(AssertUnwindSafe(f));
    (r, start.elapsed())
}

pub fn run<T, M, S>(solve: S, expected: T, sample: Result<String, String>, input: &str)
where
    T: Debug + PartialEq,
    S: Solve<T, M>,
{
    let opts = parse_opts();

    println!("{BOLD}🎄 ADVENT OF CODE 🎄{RESET}");
    println!("{BLUE}{LINE}{RESET}");

    // 1. Sample run (debug output on)
    match sample {
        Ok(sample) => {
            VERBOSE.store(true, Ordering::Relaxed);
            let (res, dur) = timed(|| solve.call(&sample, Kind::Sample));
            VERBOSE.store(opts.verbose, Ordering::Relaxed);

            match res {
                Err(_) => {
                    println!("{RED}💥 SAMPLE PANICKED{RESET} after {dur:.2?}");
                    return;
                }
                Ok(ans) if ans != expected => {
                    println!("{RED}❌ SAMPLE FAILED.{RESET}");
                    println!("   Expected: {GREEN}{expected:?}{RESET}");
                    println!("   Got:      {RED}{ans:?}{RESET}");
                    println!("{BLUE}{LINE}{RESET}");
                    return;
                }
                Ok(_) => {
                    println!("{GREEN}✅ Sample Passed!{RESET}");
                    println!("   Time: {dur:.2?}");
                }
            }
        }
        Err(tried) => {
            println!("{YELLOW}⚠️  No sample file found ({tried}). Skipping sample check.{RESET}");
        }
    }
    println!("{BLUE}{LINE}{RESET}");

    if opts.sample_only {
        return;
    }

    // 2. Real input
    println!("{BOLD}🚀 Running Real Input...{RESET}");
    let mem_before = memory_stats().map(|s| s.physical_mem).unwrap_or(0);

    let (res, dur) = timed(|| black_box(solve.call(black_box(input), Kind::Real)));

    let mem_after = memory_stats().map(|s| s.physical_mem).unwrap_or(0);
    let mem_used = mem_after.saturating_sub(mem_before);

    let ans = match res {
        Ok(ans) => ans,
        Err(_) => {
            println!("{RED}💥 REAL INPUT PANICKED{RESET} after {dur:.2?}");
            return;
        }
    };

    println!("{BLUE}{LINE}{RESET}");
    println!("{GREEN}🎉 FINAL ANSWER: {BOLD}{RESET}");
    println!("   {BOLD} > {ans:?} < {RESET}");
    println!("{BLUE}{LINE}{RESET}");
    println!("   Time: {ITALIC}{dur:.2?}{RESET}");
    println!("   Mem:  {ITALIC}{}{RESET}", format_mem(mem_used));

    match copy_to_clipboard(&format!("{ans:?}")) {
        Some(tool) => println!("   📋 Copied to clipboard ({tool})"),
        None => println!("   {YELLOW}📋 No clipboard tool found (wl-copy / xclip / pbcopy){RESET}"),
    }

    // 3. Benchmark
    if opts.bench {
        println!("{BLUE}{LINE}{RESET}");
        bench::<T, M, S>(&solve, input);
    }
}

fn bench<T, M, S: Solve<T, M>>(solve: &S, input: &str) {
    const MAX_RUNS: usize = 1000;
    const BUDGET: Duration = Duration::from_secs(3);

    let mut times: Vec<Duration> = Vec::new();
    let start = Instant::now();
    while times.len() < MAX_RUNS && start.elapsed() < BUDGET {
        let t = Instant::now();
        black_box(solve.call(black_box(input), Kind::Real));
        times.push(t.elapsed());
    }
    times.sort();
    let n = times.len();
    let total: Duration = times.iter().sum();
    println!("{BOLD}⏱  Benchmark ({n} runs){RESET}");
    println!("   min:    {:.2?}", times[0]);
    println!("   median: {:.2?}", times[n / 2]);
    println!("   mean:   {:.2?}", total / n as u32);
}

fn copy_to_clipboard(text: &str) -> Option<&'static str> {
    const TOOLS: [(&str, &[&str]); 3] = [
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("pbcopy", &[]),
    ];
    for (cmd, args) in TOOLS {
        let Ok(mut child) = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        let Some(mut stdin) = child.stdin.take() else {
            continue;
        };
        let wrote = stdin.write_all(text.as_bytes()).is_ok();
        drop(stdin); // close so the tool sees EOF
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        if wrote && ok {
            return Some(cmd);
        }
    }
    None
}

fn format_mem(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
