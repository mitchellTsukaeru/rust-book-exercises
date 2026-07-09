//! Progress tracker TUI for the Rust-book exercises.
//!
//! A zero-dependency terminal UI (std only — matching this repo's "no external
//! crates" rule) that lists every `[[example]]` task, runs it, and remembers
//! pass/fail progress in `progress.txt`.
//!
//! RUN:  cargo run --bin tracker
//!
//! Keys:
//!   j / k / ↑ / ↓   move          g / G   top / bottom
//!   Enter / Space    expand chapter, or run the selected task
//!   r                run selected task        R   run every task
//!   e                open selected task in nvim (nvim required)
//!   s                save progress.txt        q   quit
//!
//! A task is "done" when `cargo run --example <name>` exits 0. Unfinished tasks
//! still contain `todo!()` (which panics), so they're shown as TODO; a task with
//! no `todo!()` that still fails is shown as FAILING.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

// ── Model ──────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Done,
    Failing,
    Todo,
    Unknown,
}

impl Status {
    fn word(self) -> &'static str {
        match self {
            Status::Done => "DONE",
            Status::Failing => "FAILING",
            Status::Todo => "TODO",
            Status::Unknown => "UNKNOWN",
        }
    }
    fn mark(self) -> &'static str {
        match self {
            Status::Done => "[x]",
            Status::Failing => "[!]",
            Status::Todo => "[ ]",
            Status::Unknown => "[?]",
        }
    }
    // colored single glyph for the TUI
    fn glyph(self) -> &'static str {
        match self {
            Status::Done => "\x1b[32m✓\x1b[0m",    // green
            Status::Failing => "\x1b[31m✗\x1b[0m", // red
            Status::Todo => "\x1b[90m○\x1b[0m",    // dim
            Status::Unknown => "\x1b[33m?\x1b[0m", // yellow
        }
    }
}

struct Task {
    name: String,       // e.g. ch05_task01_define
    path: String,       // examples/chapter05/task01_define.rs
    chapter: u32,       // 5
    status: Status,
    last_run: Option<String>, // ISO-ish UTC string
}

struct Chapter {
    num: u32,
    title: &'static str,
    tasks: Vec<usize>, // indices into `tasks`
    expanded: bool,
}

fn chapter_title(num: u32) -> &'static str {
    match num {
        3 => "Common concepts",
        4 => "Ownership",
        5 => "Structs",
        6 => "Enums & matching",
        8 => "Collections",
        9 => "Error handling",
        10 => "Generics / traits / lifetimes",
        12 => "minigrep (write the tests)",
        13 => "Closures & iterators",
        15 => "Smart pointers",
        16 => "Concurrency",
        18 => "OOP features",
        19 => "Patterns & matching",
        20 => "Advanced features",
        21 => "Final project",
        _ => "Chapter",
    }
}

// ── Cargo.toml discovery ─────────────────────────────────────────────────────

/// Parse `[[example]]` blocks out of Cargo.toml (plain string scan, no regex).
fn discover_tasks() -> Vec<Task> {
    let toml = fs::read_to_string("Cargo.toml").unwrap_or_default();
    let mut tasks = Vec::new();
    let mut in_example = false;
    let mut name: Option<String> = None;
    let mut path: Option<String> = None;

    let flush = |name: &mut Option<String>, path: &mut Option<String>, out: &mut Vec<Task>| {
        if let (Some(n), Some(p)) = (name.take(), path.take()) {
            let chapter = parse_chapter(&n);
            out.push(Task {
                name: n,
                path: p,
                chapter,
                status: Status::Unknown,
                last_run: None,
            });
        }
    };

    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with("[[") {
            // starting a new table — flush any pending example
            flush(&mut name, &mut path, &mut tasks);
            in_example = t == "[[example]]";
            continue;
        }
        if t.starts_with('[') {
            flush(&mut name, &mut path, &mut tasks);
            in_example = false;
            continue;
        }
        if !in_example {
            continue;
        }
        if let Some(v) = toml_str(t, "name") {
            name = Some(v);
        } else if let Some(v) = toml_str(t, "path") {
            path = Some(v);
        }
    }
    flush(&mut name, &mut path, &mut tasks);
    tasks
}

/// Extract the quoted value of `key = "..."`, else None.
fn toml_str(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?.trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let inner = rest.strip_prefix('"')?;
    let end = inner.find('"')?;
    Some(inner[..end].to_string())
}

/// `ch05_task01_define` -> 5
fn parse_chapter(name: &str) -> u32 {
    let digits: String = name
        .strip_prefix("ch")
        .unwrap_or(name)
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().unwrap_or(0)
}

fn group_chapters(tasks: &[Task]) -> Vec<Chapter> {
    let mut chapters: Vec<Chapter> = Vec::new();
    for (i, t) in tasks.iter().enumerate() {
        match chapters.iter_mut().find(|c| c.num == t.chapter) {
            Some(c) => c.tasks.push(i),
            None => chapters.push(Chapter {
                num: t.chapter,
                title: chapter_title(t.chapter),
                tasks: vec![i],
                expanded: false,
            }),
        }
    }
    chapters.sort_by_key(|c| c.num);
    chapters
}

// ── Status detection ─────────────────────────────────────────────────────────

fn has_todo(path: &str) -> bool {
    fs::read_to_string(path)
        .map(|s| s.contains("todo!("))
        .unwrap_or(false)
}

/// Initial status from the file itself: an unimplemented file is always TODO.
fn scan_status(task: &Task) -> Status {
    if has_todo(&task.path) {
        Status::Todo
    } else {
        task.status // keep whatever was restored (Done/Failing/Unknown)
    }
}

// ── Persistence ──────────────────────────────────────────────────────────────

const PROGRESS_FILE: &str = "progress.txt";

/// Restore statuses + timestamps saved from a previous session.
fn load_progress(tasks: &mut [Task]) {
    let Ok(text) = fs::read_to_string(PROGRESS_FILE) else {
        return;
    };
    for line in text.lines() {
        let t = line.trim_start();
        if !(t.starts_with("[x]") || t.starts_with("[!]") || t.starts_with("[ ]") || t.starts_with("[?]")) {
            continue;
        }
        let mut it = t[3..].split_whitespace();
        let (Some(name), Some(word)) = (it.next(), it.next()) else {
            continue;
        };
        let ts = it.next().filter(|s| *s != "-").map(|s| s.to_string());
        let status = match word {
            "DONE" => Status::Done,
            "FAILING" => Status::Failing,
            "TODO" => Status::Todo,
            _ => Status::Unknown,
        };
        if let Some(task) = tasks.iter_mut().find(|x| x.name == name) {
            task.status = status;
            task.last_run = ts;
        }
    }
}

fn save_progress(tasks: &[Task], chapters: &[Chapter]) {
    let done = tasks.iter().filter(|t| t.status == Status::Done).count();
    let mut out = String::new();
    out.push_str(&format!(
        "# Rust exercises — progress   (updated {})\n",
        now_iso()
    ));
    out.push_str(&format!("# total: {}/{} done\n\n", done, tasks.len()));

    for t in tasks {
        out.push_str(&format!(
            "{} {:<48} {:<8} {}\n",
            t.status.mark(),
            t.name,
            t.status.word(),
            t.last_run.as_deref().unwrap_or("-"),
        ));
    }
    out.push('\n');
    for c in chapters {
        let d = c
            .tasks
            .iter()
            .filter(|&&i| tasks[i].status == Status::Done)
            .count();
        out.push_str(&format!(
            "## ch{:02} {:<32} {}/{}\n",
            c.num,
            c.title,
            d,
            c.tasks.len()
        ));
    }
    let _ = fs::write(PROGRESS_FILE, out);
}

// ── Time (pure std, no chrono) ───────────────────────────────────────────────

fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    iso_from_epoch(secs)
}

fn iso_from_epoch(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let (h, mi, s) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Howard Hinnant's days-from-civil, inverted. `days` = days since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0,399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0,365]
    let mp = (5 * doy + 2) / 153; // [0,11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1,31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1,12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ── Terminal (raw mode via stty, no libc) ────────────────────────────────────

struct Term {
    original: Option<String>, // `stty -g` snapshot to restore
}

impl Term {
    fn enter() -> Term {
        let original = stty_capture(&["-g"]);
        stty(&["raw", "-echo"]);
        print!("\x1b[?1049h\x1b[?25l"); // alt screen + hide cursor
        let _ = std::io::stdout().flush();
        Term { original }
    }

    fn leave(&self) {
        print!("\x1b[?25h\x1b[?1049l"); // show cursor + leave alt screen
        let _ = std::io::stdout().flush();
        match &self.original {
            Some(s) => stty(&[s]),
            None => stty(&["sane"]),
        }
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        self.leave();
    }
}

fn open_tty() -> Option<File> {
    OpenOptions::new().read(true).write(true).open("/dev/tty").ok()
}

fn stty(args: &[&str]) {
    if let Some(tty) = open_tty() {
        let _ = Command::new("stty")
            .args(args)
            .stdin(Stdio::from(tty))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn stty_capture(args: &[&str]) -> Option<String> {
    let tty = open_tty()?;
    let out = Command::new("stty")
        .args(args)
        .stdin(Stdio::from(tty))
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

// ── Input ────────────────────────────────────────────────────────────────────

enum Key {
    Up,
    Down,
    Top,
    Bottom,
    Enter,
    RunSel,
    RunAll,
    Edit,
    Save,
    Quit,
    Other,
}

fn read_key() -> Key {
    let mut buf = [0u8; 8];
    let n = match std::io::stdin().read(&mut buf) {
        Ok(0) | Err(_) => return Key::Quit,
        Ok(n) => n,
    };
    let b = &buf[..n];
    // arrow keys: ESC [ A/B  (may arrive as one read in raw mode)
    if b.len() >= 3 && b[0] == 0x1b && b[1] == b'[' {
        return match b[2] {
            b'A' => Key::Up,
            b'B' => Key::Down,
            _ => Key::Other,
        };
    }
    match b[0] {
        b'j' => Key::Down,
        b'k' => Key::Up,
        b'g' => Key::Top,
        b'G' => Key::Bottom,
        b'\r' | b'\n' | b' ' => Key::Enter,
        b'r' => Key::RunSel,
        b'R' => Key::RunAll,
        b'e' => Key::Edit,
        b's' => Key::Save,
        b'q' | 3 /* ctrl-c */ => Key::Quit,
        _ => Key::Other,
    }
}

// ── View / rows ──────────────────────────────────────────────────────────────

/// A visible line the cursor can land on.
enum Row {
    Chapter(usize),    // index into chapters
    Task(usize, usize), // (chapter idx, task idx-in-chapter)
}

fn build_rows(chapters: &[Chapter]) -> Vec<Row> {
    let mut rows = Vec::new();
    for (ci, c) in chapters.iter().enumerate() {
        rows.push(Row::Chapter(ci));
        if c.expanded {
            for ti in 0..c.tasks.len() {
                rows.push(Row::Task(ci, ti));
            }
        }
    }
    rows
}

fn gauge(done: usize, total: usize) -> String {
    let mut s = String::new();
    for i in 0..total {
        s.push_str(if i < done { "●" } else { "○" });
    }
    s
}

// ── Render ───────────────────────────────────────────────────────────────────

fn render(chapters: &[Chapter], tasks: &[Task], rows: &[Row], sel: usize, msg: &str) {
    let done_total = tasks.iter().filter(|t| t.status == Status::Done).count();
    let mut o = String::new();
    o.push_str("\x1b[2J\x1b[H"); // clear + home

    let width = 30usize;
    let filled = if tasks.is_empty() {
        0
    } else {
        done_total * width / tasks.len()
    };
    o.push_str("\x1b[1m Rust exercises — progress tracker\x1b[0m\r\n");
    o.push_str(&format!(
        " {}/{} tasks done  \x1b[32m{}\x1b[90m{}\x1b[0m\r\n\r\n",
        done_total,
        tasks.len(),
        gauge(filled, filled),
        gauge(0, width - filled),
    ));

    for (i, row) in rows.iter().enumerate() {
        let cursor = if i == sel { "\x1b[7m>\x1b[0m" } else { " " };
        match row {
            Row::Chapter(ci) => {
                let c = &chapters[*ci];
                let d = c
                    .tasks
                    .iter()
                    .filter(|&&t| tasks[t].status == Status::Done)
                    .count();
                let arrow = if c.expanded { "▾" } else { "▸" };
                let tick = if d == c.tasks.len() { " \x1b[32m✓\x1b[0m" } else { "" };
                o.push_str(&format!(
                    "{cursor} {arrow} \x1b[1mch{:02}\x1b[0m {:<30} \x1b[90m{}\x1b[0m  {}/{}{}\r\n",
                    c.num,
                    c.title,
                    gauge(d, c.tasks.len()),
                    d,
                    c.tasks.len(),
                    tick,
                ));
            }
            Row::Task(ci, ti) => {
                let t = &tasks[chapters[*ci].tasks[*ti]];
                let when = t.last_run.as_deref().unwrap_or("");
                o.push_str(&format!(
                    "{cursor}     {} {:<44} \x1b[90m{}\x1b[0m\r\n",
                    t.status.glyph(),
                    t.name,
                    when,
                ));
            }
        }
    }

    o.push_str("\r\n\x1b[90m [j/k] move  [g/G] top/bottom  [enter] expand/run  [r] run  [R] run all  [e] nvim  [s] save  [q] quit\x1b[0m\r\n");
    if !msg.is_empty() {
        o.push_str(&format!(" \x1b[36m{msg}\x1b[0m\r\n"));
    }
    print!("{o}");
    let _ = std::io::stdout().flush();
}

// ── Actions ──────────────────────────────────────────────────────────────────

/// Run one example; returns the new status. stdout/stderr suppressed so the
/// alt-screen isn't corrupted by cargo/compiler output.
fn run_task(task: &mut Task) -> Status {
    let status = Command::new("cargo")
        .args(["run", "--quiet", "--example", &task.name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let ok = matches!(status, Ok(s) if s.success());
    let new = if ok {
        Status::Done
    } else if has_todo(&task.path) {
        Status::Todo
    } else {
        Status::Failing
    };
    task.status = new;
    task.last_run = Some(now_iso());
    new
}

/// Open the task in nvim, restoring cooked mode around it. Returns a status msg.
fn edit_task(term: &Term, task: &mut Task) -> String {
    // Drop to cooked mode + normal screen for the editor.
    term.leave();
    let res = Command::new("nvim").arg(&task.path).status();
    // Back to the TUI.
    stty(&["raw", "-echo"]);
    print!("\x1b[?1049h\x1b[?25l");
    let _ = std::io::stdout().flush();

    match res {
        Ok(_) => {
            // Re-scan: if they removed todo!(), a stale TODO becomes UNKNOWN
            // (needs a re-run to confirm); otherwise keep the file's verdict.
            if has_todo(&task.path) {
                task.status = Status::Todo;
            } else if task.status == Status::Todo {
                task.status = Status::Unknown;
            }
            format!("edited {} — press r to re-check", task.name)
        }
        Err(_) => "nvim not found — it is required for [e]".to_string(),
    }
}

// ── Main loop ────────────────────────────────────────────────────────────────

fn main() {
    // Must run from the repo root (where Cargo.toml lives).
    let mut tasks = discover_tasks();
    if tasks.is_empty() {
        eprintln!("No [[example]] tasks found. Run from the repo root.");
        std::process::exit(1);
    }
    load_progress(&mut tasks);
    for t in tasks.iter_mut() {
        t.status = scan_status(t);
    }
    let mut chapters = group_chapters(&tasks);

    // Restore the terminal even on panic.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        stty(&["sane"]);
        print!("\x1b[?25h\x1b[?1049l");
        let _ = std::io::stdout().flush();
        default_hook(info);
    }));

    let term = Term::enter();
    let mut sel = 0usize;
    let mut msg = String::from("loaded — [enter] a chapter to expand, [r] to run a task");

    loop {
        let rows = build_rows(&chapters);
        if sel >= rows.len() {
            sel = rows.len().saturating_sub(1);
        }
        render(&chapters, &tasks, &rows, sel, &msg);

        match read_key() {
            Key::Quit => break,
            Key::Up => sel = sel.saturating_sub(1),
            Key::Down => {
                if sel + 1 < rows.len() {
                    sel += 1;
                }
            }
            Key::Top => sel = 0,
            Key::Bottom => sel = rows.len().saturating_sub(1),
            Key::Enter => match rows[sel] {
                Row::Chapter(ci) => {
                    chapters[ci].expanded = !chapters[ci].expanded;
                    msg.clear();
                }
                Row::Task(ci, ti) => {
                    let idx = chapters[ci].tasks[ti];
                    msg = format!("running {} …", tasks[idx].name);
                    render(&chapters, &tasks, &rows, sel, &msg);
                    let st = run_task(&mut tasks[idx]);
                    msg = format!("{} → {}", tasks[idx].name, st.word());
                    save_progress(&tasks, &chapters);
                }
            },
            Key::RunSel => {
                if let Row::Task(ci, ti) = rows[sel] {
                    let idx = chapters[ci].tasks[ti];
                    msg = format!("running {} …", tasks[idx].name);
                    render(&chapters, &tasks, &rows, sel, &msg);
                    let st = run_task(&mut tasks[idx]);
                    msg = format!("{} → {}", tasks[idx].name, st.word());
                    save_progress(&tasks, &chapters);
                } else {
                    msg = "select a task row (expand a chapter first)".to_string();
                }
            }
            Key::RunAll => {
                let n = tasks.len();
                for i in 0..n {
                    msg = format!("running all … {}/{}  {}", i + 1, n, tasks[i].name);
                    render(&chapters, &tasks, &rows, sel, &msg);
                    run_task(&mut tasks[i]);
                }
                let done = tasks.iter().filter(|t| t.status == Status::Done).count();
                msg = format!("ran all — {}/{} done", done, n);
                save_progress(&tasks, &chapters);
            }
            Key::Edit => match rows[sel] {
                Row::Task(ci, ti) => {
                    let idx = chapters[ci].tasks[ti];
                    msg = edit_task(&term, &mut tasks[idx]);
                    save_progress(&tasks, &chapters);
                }
                Row::Chapter(_) => msg = "select a task row to edit".to_string(),
            },
            Key::Save => {
                save_progress(&tasks, &chapters);
                msg = format!("saved {}", PROGRESS_FILE);
            }
            Key::Other => {}
        }
    }

    save_progress(&tasks, &chapters);
    // `term` Drop restores the terminal here.
    drop(term);
    let done = tasks.iter().filter(|t| t.status == Status::Done).count();
    println!("progress saved to {PROGRESS_FILE} — {done}/{} done", tasks.len());
}
