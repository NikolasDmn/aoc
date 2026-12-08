//! Answer submission (`--submit`) with a local record so known-wrong answers
//! are never sent twice. Uses `curl` (like the scaffolding script) and the
//! session cookie in `.session`.
//!
//! The day and part come from the binary name (`6_2` = day 6, part 2); the
//! year from `AOC_YEAR`, else a `y20xx` folder in the binary's or cwd's path, else the
//! current year. Set `AOC_USER_AGENT` to your contact info, as AoC asks.
use crate::{GREEN, RED, RESET, YELLOW};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Verdict {
    Correct,
    High,
    Low,
    Wrong,
    /// Rate limited; holds the "You have ... left to wait" text.
    TooSoon(String),
    AlreadySolved,
    Unknown(String),
}

/// Interpret the HTML AoC returns for an answer POST.
pub fn classify(html: &str) -> Verdict {
    let text = article_text(html);
    if text.contains("That's the right answer") {
        Verdict::Correct
    } else if text.contains("You gave an answer too recently") {
        Verdict::TooSoon(extract_wait(&text))
    } else if text.contains("Did you already complete it") {
        Verdict::AlreadySolved
    } else if text.contains("not the right answer") {
        if text.contains("too high") {
            Verdict::High
        } else if text.contains("too low") {
            Verdict::Low
        } else {
            Verdict::Wrong
        }
    } else {
        Verdict::Unknown(text.chars().take(300).collect())
    }
}

fn article_text(html: &str) -> String {
    let body = match (html.find("<article>"), html.find("</article>")) {
        (Some(a), Some(b)) if a < b => &html[a..b],
        _ => html,
    };
    let mut out = String::new();
    let mut in_tag = false;
    for c in body.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_wait(text: &str) -> String {
    match (text.find("You have "), text.find("left to wait")) {
        (Some(a), Some(b)) if a < b => text[a..b + "left to wait".len()].to_string(),
        _ => "wait a bit before trying again".to_string(),
    }
}

/// `"abc"` (Debug of a String) -> `abc`; anything else unchanged.
fn clean(debug_repr: &str) -> String {
    let s = debug_repr.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        s.to_string()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Gate {
    Go,
    AlreadyCorrect,
    Refuse(String),
}

/// Decide from earlier submissions `(verdict, answer)` whether to send `answer`.
pub fn gate(known: &[(String, String)], answer: &str) -> Gate {
    for (v, a) in known {
        if v == "correct" {
            return if a == answer {
                Gate::AlreadyCorrect
            } else {
                Gate::Refuse(format!("differs from the accepted answer {a}"))
            };
        }
    }
    for (v, a) in known {
        if a == answer {
            return Gate::Refuse(format!("already tried: it was {v}"));
        }
    }
    if let Ok(n) = answer.parse::<i64>() {
        for (v, a) in known {
            if let Ok(k) = a.parse::<i64>() {
                if v == "high" && n >= k {
                    return Gate::Refuse(format!("{k} was already too high, and {n} is not lower"));
                }
                if v == "low" && n <= k {
                    return Gate::Refuse(format!("{k} was already too low, and {n} is not higher"));
                }
            }
        }
    }
    Gate::Go
}

fn store_path() -> PathBuf {
    PathBuf::from(".aoc/submissions.tsv")
}

fn load(year: i32, day: u32, part: u32) -> Vec<(String, String)> {
    let Ok(text) = fs::read_to_string(store_path()) else {
        return vec![];
    };
    let key = format!("{year}\t{day}\t{part}\t");
    text.lines()
        .filter_map(|l| l.strip_prefix(&key))
        .filter_map(|rest| rest.split_once('\t'))
        .map(|(v, a)| (v.to_string(), a.to_string()))
        .collect()
}

fn save(year: i32, day: u32, part: u32, verdict: &str, answer: &str) {
    let _ = fs::create_dir_all(".aoc");
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(store_path())
    {
        let _ = writeln!(f, "{year}\t{day}\t{part}\t{verdict}\t{answer}");
    }
}

pub fn detect_year() -> i32 {
    if let Some(y) = std::env::var("AOC_YEAR").ok().and_then(|v| v.parse().ok()) {
        return y;
    }
    // A `y2026` (or `2026`) folder in the binary's path (target/y2026/...)
    // or in the current directory.
    let year_in = |p: &std::path::Path| -> Option<i32> {
        p.components().rev().find_map(|c| {
            let s = c.as_os_str().to_str()?;
            let s = s.strip_prefix('y').unwrap_or(s);
            (s.len() == 4 && s.starts_with("20") && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse().ok())?
        })
    };
    let exe = std::env::current_exe().ok();
    let cwd = std::env::current_dir().ok();
    if let Some(y) = exe.as_deref().and_then(year_in).or_else(|| cwd.as_deref().and_then(year_in)) {
        return y;
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    1970 + (secs / 31_556_952) as i32
}

/// (day, part) from the running binary's name, e.g. `6_2`.
pub fn bin_ident() -> Option<(u32, u32)> {
    let exe = std::env::current_exe().ok()?;
    let stem = exe.file_stem()?.to_str()?.to_string();
    let (d, p) = stem.split_once('_')?;
    Some((d.parse().ok()?, p.parse().ok()?))
}

/// Submit `debug_repr` (the `{:?}` of the answer) for this binary's day/part.
/// Asks for confirmation unless `yes`.
pub fn submit(debug_repr: &str, yes: bool) {
    let answer = clean(debug_repr);
    let Some((day, part)) = bin_ident() else {
        println!("{RED}submit: can't tell day/part from the binary name (expected N_P){RESET}");
        return;
    };
    let year = detect_year();

    if answer.is_empty() || answer == "0" {
        println!(
            "{YELLOW}submit: answer is {answer:?}, looks like the template. Not sending.{RESET}"
        );
        return;
    }

    let known = load(year, day, part);
    match gate(&known, &answer) {
        Gate::AlreadyCorrect => {
            println!("{GREEN}✓ already accepted: {answer}{RESET}");
            return;
        }
        Gate::Refuse(why) => {
            println!("{RED}submit: not sending {answer}: {why}{RESET}");
            return;
        }
        Gate::Go => {}
    }

    let Some(cookie) = fs::read_to_string(".session")
        .ok()
        .map(|s| s.split_whitespace().collect::<String>())
        .filter(|s| !s.is_empty())
    else {
        println!("{RED}submit: no .session file with your cookie{RESET}");
        return;
    };
    let cookie = if cookie.starts_with("session=") {
        cookie
    } else {
        format!("session={cookie}")
    };

    if !yes {
        print!("   Submit {answer} for {year} day {day} part {part}? [y/N] ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() || !line.trim().eq_ignore_ascii_case("y") {
            println!("   not submitted");
            return;
        }
    }

    let ua = std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| {
        "aoc-rust-framework (set AOC_USER_AGENT with your contact)".to_string()
    });
    let url = format!("https://adventofcode.com/{year}/day/{day}/answer");
    let out = Command::new("curl")
        .args(["-sS", "-A", &ua, "--cookie", &cookie])
        .args(["--data-urlencode", &format!("level={part}")])
        .args(["--data-urlencode", &format!("answer={answer}")])
        .arg(&url)
        .output();
    let out = match out {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            println!(
                "{RED}submit: curl failed: {}{RESET}",
                String::from_utf8_lossy(&o.stderr).trim()
            );
            return;
        }
        Err(e) => {
            println!("{RED}submit: can't run curl: {e}{RESET}");
            return;
        }
    };

    match classify(&String::from_utf8_lossy(&out.stdout)) {
        Verdict::Correct => {
            save(year, day, part, "correct", &answer);
            println!("{GREEN}⭐ Correct! ({answer}){RESET}");
        }
        Verdict::High => {
            save(year, day, part, "high", &answer);
            println!("{RED}✗ {answer} is too high{RESET}");
        }
        Verdict::Low => {
            save(year, day, part, "low", &answer);
            println!("{RED}✗ {answer} is too low{RESET}");
        }
        Verdict::Wrong => {
            save(year, day, part, "wrong", &answer);
            println!("{RED}✗ {answer} is wrong{RESET}");
        }
        Verdict::TooSoon(wait) => println!("{YELLOW}⏳ Too soon. {wait}. Not recorded.{RESET}"),
        Verdict::AlreadySolved => {
            println!("{YELLOW}This part is already solved (or not unlocked).{RESET}")
        }
        Verdict::Unknown(text) => println!("{YELLOW}Unrecognized response: {text}{RESET}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(msg: &str) -> String {
        format!("<html><main><article><p>{msg}</p></article></main></html>")
    }

    #[test]
    fn classify_responses() {
        assert_eq!(
            classify(&page(
                "That's the right answer!  You are <span>one gold star</span> closer"
            )),
            Verdict::Correct
        );
        assert_eq!(
            classify(&page(
                "That's not the right answer; your answer is too high.  If you're stuck"
            )),
            Verdict::High
        );
        assert_eq!(
            classify(&page(
                "That's not the right answer; your answer is too low."
            )),
            Verdict::Low
        );
        assert_eq!(
            classify(&page("That's not the right answer.  Please wait")),
            Verdict::Wrong
        );
        assert_eq!(
            classify(&page(
                "You don't seem to be solving the right level.  Did you already complete it?"
            )),
            Verdict::AlreadySolved
        );
        match classify(&page(
            "You gave an answer too recently; you have to wait after submitting an answer before trying again.  You have 59s left to wait.",
        )) {
            Verdict::TooSoon(w) => assert_eq!(w, "You have 59s left to wait"),
            other => panic!("{other:?}"),
        }
        assert!(matches!(classify("<html>nope</html>"), Verdict::Unknown(_)));
    }

    #[test]
    fn apostrophe_entity() {
        assert_eq!(
            classify(&page("That&#39;s the right answer!")),
            Verdict::Correct
        );
    }

    #[test]
    fn clean_strips_string_quotes() {
        assert_eq!(clean("\"1,2\""), "1,2");
        assert_eq!(clean("123"), "123");
        assert_eq!(clean("(1, 2)"), "(1, 2)");
        assert_eq!(clean("\"a\\\"b\""), "a\"b");
    }

    fn rec(v: &str, a: &str) -> (String, String) {
        (v.to_string(), a.to_string())
    }

    #[test]
    fn gate_rules() {
        assert_eq!(gate(&[], "5"), Gate::Go);
        assert_eq!(gate(&[rec("correct", "5")], "5"), Gate::AlreadyCorrect);
        assert!(matches!(gate(&[rec("correct", "5")], "6"), Gate::Refuse(_)));
        assert!(matches!(gate(&[rec("wrong", "5")], "5"), Gate::Refuse(_)));
        assert_eq!(gate(&[rec("wrong", "5")], "6"), Gate::Go);
        let known = [rec("high", "100"), rec("low", "10")];
        assert!(matches!(gate(&known, "100"), Gate::Refuse(_)));
        assert!(matches!(gate(&known, "150"), Gate::Refuse(_)));
        assert!(matches!(gate(&known, "10"), Gate::Refuse(_)));
        assert!(matches!(gate(&known, "3"), Gate::Refuse(_)));
        assert_eq!(gate(&known, "50"), Gate::Go);
    }
}
