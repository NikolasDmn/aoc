use crate::{memtrack, submit, timing, viz};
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
pub struct PlainRes;
pub struct WithKindRes;

/// What `solution!` accepts. Any of these signatures works, the right one is
/// picked automatically from the function you pass:
///
/// - `fn(&str) -> T`
/// - `fn(&str, Kind) -> T`
/// - `fn(&str) -> Result<T, E>` (so you can use `?`; `E` only needs `Display`)
/// - `fn(&str, Kind) -> Result<T, E>`
pub trait Solve<T, M> {
    /// `Err` carries the message of an error returned by the solver.
    fn call(&self, input: &str, kind: Kind) -> Result<T, String>;
}

impl<T, F: Fn(&str) -> T> Solve<T, Plain> for F {
    fn call(&self, input: &str, _: Kind) -> Result<T, String> {
        Ok(self(input))
    }
}

impl<T, F: Fn(&str, Kind) -> T> Solve<T, WithKind> for F {
    fn call(&self, input: &str, kind: Kind) -> Result<T, String> {
        Ok(self(input, kind))
    }
}

impl<T, E: std::fmt::Display, F: Fn(&str) -> Result<T, E>> Solve<T, PlainRes> for F {
    fn call(&self, input: &str, _: Kind) -> Result<T, String> {
        self(input).map_err(|e| e.to_string())
    }
}

impl<T, E: std::fmt::Display, F: Fn(&str, Kind) -> Result<T, E>> Solve<T, WithKindRes> for F {
    fn call(&self, input: &str, kind: Kind) -> Result<T, String> {
        self(input, kind).map_err(|e| e.to_string())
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
    warnings: bool,
    machine: bool,
    submit: bool,
    yes: bool,
    time: bool,
    viz: bool,
    viz_delay: Option<u64>,
}

fn parse_opts() -> Opts {
    let mut o = Opts::default();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--sample" => o.sample_only = true,
            "--bench" => o.bench = true,
            "--verbose" | "-v" => o.verbose = true,
            "--warnings" | "-w" => o.warnings = true,
            "--machine" => o.machine = true,
            "--submit" => o.submit = true,
            "--yes" | "-y" => o.yes = true,
            "--time" | "-t" => o.time = true,
            "--viz" => o.viz = true,
            a if a.starts_with("--viz-delay=") => {
                o.viz_delay = a["--viz-delay=".len()..].parse().ok();
                o.viz = true;
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            other => eprintln!("{YELLOW}⚠️  unknown flag: {other}{RESET}"),
        }
    }
    o
}

fn print_help() {
    println!("{BOLD}Usage:{RESET} cargo run --release --bin <name> -- [FLAGS]");
    println!();
    println!("{BOLD}Flags:{RESET}");
    println!("  --sample         Run only the sample, then stop");
    println!("  --bench          Benchmark the real input (up to 1000 runs / 3s)");
    println!("  -v, --verbose    Keep aoc::debug! output on for the real input");
    println!("  -w, --warnings   Show framework warnings (missing sample, no clipboard tool)");
    println!("  --submit         After the real run, submit the answer (asks first)");
    println!("  -y, --yes        Skip the --submit confirmation");
    println!("  -t, --time       Print aoc::time! timings (also on with --verbose)");
    println!("  --viz            Show aoc::viz frames (--viz-delay=MS sets the frame time)");
    println!(
        "  --machine        One tab-separated AOC_RESULT line, no pretty output (used by `all`)"
    );
    println!("  -h, --help       Show this help");
    println!();
    println!("{BOLD}Notes:{RESET}");
    println!("  sample.txt is read at runtime next to the source file (missing = warning).");
    println!("  input.txt is embedded at compile time.");
    println!("  A solver may take (input) or (input, aoc::Kind) to tell sample from real.");
    println!("  The final answer is copied to the clipboard (wl-copy, xclip or pbcopy).");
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
    let pretty = !opts.machine;
    viz::set_enabled(opts.viz && pretty);
    timing::set_enabled((opts.time || opts.verbose) && pretty);
    if let Some(ms) = opts.viz_delay {
        viz::set_delay_ms(ms);
    }
    macro_rules! say {
        ($($arg:tt)*) => { if pretty { println!($($arg)*); } };
    }
    // Machine mode: one line the `all` runner parses. Fields:
    // sample status (pass|fail|panic|missing|skipped), sample answer,
    // real answer, time in ns (median when --bench), memory delta in bytes.
    let emit = |status: &str, sample_ans: &str, ans: &str, ns: u128, mem: usize| {
        if !pretty {
            println!("AOC_RESULT\t{status}\t{sample_ans}\t{ans}\t{ns}\t{mem}");
        }
    };

    say!("{BOLD}🎄 ADVENT OF CODE 🎄{RESET}");
    say!("{BLUE}{LINE}{RESET}");

    // 1. Sample run (debug output on, except in machine mode)
    let mut status = "missing";
    let mut sample_ans = String::from("-");
    match sample {
        Ok(sample) => {
            VERBOSE.store(pretty, Ordering::Relaxed);
            let (res, dur) = timed(|| solve.call(&sample, Kind::Sample));
            VERBOSE.store(opts.verbose && pretty, Ordering::Relaxed);

            match res {
                Err(_) => {
                    say!("{RED}💥 SAMPLE PANICKED{RESET} after {dur:.2?}");
                    emit("panic", "-", "-", 0, 0);
                    return;
                }
                Ok(Err(msg)) => {
                    say!("{RED}❌ SAMPLE ERROR:{RESET} {msg}");
                    emit("error", "-", "-", 0, 0);
                    return;
                }
                Ok(Ok(ans)) if ans != expected => {
                    say!("{RED}❌ SAMPLE FAILED.{RESET}");
                    say!("   Expected: {GREEN}{expected:?}{RESET}");
                    say!("   Got:      {RED}{ans:?}{RESET}");
                    say!("{BLUE}{LINE}{RESET}");
                    emit("fail", &format!("{ans:?}"), "-", 0, 0);
                    return;
                }
                Ok(Ok(ans)) => {
                    say!("{GREEN}✅ Sample Passed!{RESET}");
                    say!("   Time: {dur:.2?}");
                    status = "pass";
                    sample_ans = format!("{ans:?}");
                }
            }
        }
        Err(tried) => {
            if opts.warnings && pretty {
                println!(
                    "{YELLOW}⚠️  No sample file found ({tried}). Skipping sample check.{RESET}"
                );
            }
        }
    }
    say!("{BLUE}{LINE}{RESET}");

    if opts.sample_only {
        emit(status, &sample_ans, "-", 0, 0);
        return;
    }

    // 2. Real input
    say!("{BOLD}🚀 Running Real Input...{RESET}");
    let mem_base = memtrack::start();

    let (res, dur) = timed(|| black_box(solve.call(black_box(input), Kind::Real)));

    let mem_used = memtrack::peak_since(mem_base);

    let ans = match res {
        Ok(Ok(ans)) => ans,
        Ok(Err(msg)) => {
            say!("{RED}❌ ERROR:{RESET} {msg}");
            emit(status, &sample_ans, "error", dur.as_nanos(), mem_used);
            return;
        }
        Err(_) => {
            say!("{RED}💥 REAL INPUT PANICKED{RESET} after {dur:.2?}");
            emit(status, &sample_ans, "panic", dur.as_nanos(), mem_used);
            return;
        }
    };

    say!("{BLUE}{LINE}{RESET}");
    say!("{GREEN}🎉 FINAL ANSWER: {BOLD}{RESET}");
    say!("   {BOLD} > {ans:?} < {RESET}");
    say!("{BLUE}{LINE}{RESET}");
    say!("   Time: {ITALIC}{dur:.2?}{RESET}");
    say!(
        "   Mem:  {ITALIC}{}{RESET} (peak heap)",
        format_mem(mem_used)
    );

    if pretty {
        match copy_to_clipboard(&format!("{ans:?}")) {
            Some(tool) => println!("   📋 Copied to clipboard ({tool})"),
            None if opts.warnings => {
                println!("   {YELLOW}📋 No clipboard tool found (wl-copy / xclip / pbcopy){RESET}")
            }
            None => {}
        }
    }

    if pretty && opts.submit {
        submit::submit(&format!("{ans:?}"), opts.yes);
    }

    // 3. Benchmark
    let mut shown = dur;
    if opts.bench {
        say!("{BLUE}{LINE}{RESET}");
        timing::set_enabled(false);
        shown = bench::<T, M, S>(&solve, input, pretty);
    }

    emit(
        status,
        &sample_ans,
        &format!("{ans:?}"),
        shown.as_nanos(),
        mem_used,
    );
}

/// Returns the median time.
fn bench<T, M, S: Solve<T, M>>(solve: &S, input: &str, pretty: bool) -> Duration {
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
    if pretty {
        println!("{BOLD}⏱  Benchmark ({n} runs){RESET}");
        println!("   min:    {:.2?}", times[0]);
        println!("   median: {:.2?}", times[n / 2]);
        println!("   mean:   {:.2?}", total / n as u32);
    }
    times[n / 2]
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
