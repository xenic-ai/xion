//! Can an LLM be the compiler? Each `.xi` program is turned into WebAssembly
//! text by the model, then checked against hidden tests and timed against Rust.
mod cases;
mod runner;
mod task;

use anyhow::{Context, Result, anyhow, bail};
use runner::{Runner, engine};
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use task::{Arg, Task, show_args};
use wasmtime::Engine;

const MAX_ATTEMPTS: usize = 4; // the first try plus three repairs
const SYSTEM: &str = "\
You are the compiler of Xion, a programming language written in plain English. \
You translate one Xion function into a WebAssembly module in the text format (WAT).

Output only the module, starting with `(module`. No explanations and no markdown.

Correctness comes first: the program must work for every input the text allows, not only for the examples. \
Then make it as fast as you can. You may pick a better algorithm than the one the text suggests, as long as the results are the same.

Rules:
- No imports. Export a memory called \"memory\" with at least 16 initial pages and no maximum.
- Export the function under the exact signature given. Numbers are signed 64-bit integers. \
A list is a pointer to consecutive little-endian i64 values and an element count. A text is a pointer to bytes and a byte length.
- A function that returns nothing in Xion, for example one that edits its argument in place, returns 0.
- Arguments never live in your initial memory pages, so those are free for scratch and data. Arguments are 16-byte aligned. \
If you need more room, use memory.grow and use only the pages it gives you: anything between your initial pages and those may belong to the caller.
- Leave the arguments unchanged unless the program says to edit them in place.
- The function may be called many times on one instance, so do not rely on memory being zero, and do not grow memory on every call without need.
- The target supports fixed-width SIMD, bulk memory, sign extension, multi-value and tail calls.";

const SYSTEM_RUST: &str = "\
You are the compiler of Xion, a programming language written in plain English. \
You translate one Xion function into a Rust library crate, which rustc then compiles to WebAssembly.

Output only the contents of lib.rs. No explanations and no markdown.

Correctness comes first: the program must work for every input the text allows, not only for the examples. \
Then make it as fast as you can. You may pick a better algorithm than the one the text suggests, as long as the results are the same.

Rules:
- Use only the standard library, including core::arch::wasm32 if it helps. Unsafe code is fine. Don't import any external functions.
- Export the function under the exact signature given. Numbers are signed 64-bit integers. \
A list is a pointer to consecutive little-endian i64 values and an element count. A text is a pointer to bytes and a byte length.
- A function that returns nothing in Xion, for example one that edits its argument in place, returns 0.
- Arguments are 16-byte aligned. Pointers are valid but may be dangling when the length is 0.
- Leave the arguments unchanged unless the program says to edit them in place.
- The function may be called many times on one instance, so do not leak memory on every call.
- It is compiled with Rust 1.96, edition 2024, for wasm32-unknown-unknown, with -O3, LTO, panic=abort and one codegen unit. \
The target supports fixed-width SIMD, bulk memory, sign extension, multi-value and tail calls.";

/// What the model writes. Both end up as WebAssembly, so they can be compared directly.
#[derive(Clone, Copy, PartialEq)]
enum Target { Wat, Rust }

impl Target {
    fn system(self) -> &'static str { if self == Target::Wat { SYSTEM } else { SYSTEM_RUST } }
    fn extension(self) -> &'static str { if self == Target::Wat { "wat" } else { "rs" } }
    fn signature(self, task: &Task) -> String { if self == Target::Wat { task.signature() } else { task.rust_signature() } }

    fn assemble(self, path: &Path) -> Result<Vec<u8>> {
        if self == Target::Wat {
            return wat::parse_str(std::fs::read_to_string(path)?).map_err(|e| anyhow!("The module does not parse: {e}"));
        }
        let out = path.with_extension("wasm");
        let result = Command::new("rustc")
            .args(["--edition=2024", "--crate-type=cdylib", "--crate-name=program", "--target=wasm32-unknown-unknown", "--cap-lints=allow"])
            .args(["-Copt-level=3", "-Clto=fat", "-Ccodegen-units=1", "-Cpanic=abort", "-Cstrip=symbols"])
            .arg("-Ctarget-feature=+simd128,+bulk-memory,+sign-ext,+multivalue,+tail-call")
            .arg("-o").arg(&out).arg(path).output()?;
        if !result.status.success() {
            bail!("It does not compile: {}", String::from_utf8_lossy(&result.stderr).chars().take(6000).collect::<String>());
        }
        Ok(std::fs::read(out)?)
    }
}

fn prompt(target: Target, task: &Task, failure: Option<(&str, &str)>) -> String {
    let mut p = format!("Xion program:\n\n{}\nSignature:\n{}\n", task.source, target.signature(task));
    if let Some((wat, problem)) = failure {
        p += &format!("\nYour previous output:\n\n{wat}\n\nIt failed:\n{problem}\n\nOutput the corrected {}.\n",
            if target == Target::Wat { "module" } else { "file" });
    }
    p
}

struct Reply { text: String, cost: f64, seconds: f64 }

fn ask(system: &str, model: &str, effort: &str, prompt: &str) -> Result<Reply> {
    let start = Instant::now();
    let mut child = Command::new("timeout")
        .args(["1200", "claude", "-p", "--model", model, "--effort", effort, "--tools", "", "--safe-mode"])
        .args(["--strict-mcp-config", "--no-session-persistence", "--output-format", "json", "--system-prompt", system])
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().context("cannot start the claude CLI")?;
    child.stdin.take().unwrap().write_all(prompt.as_bytes())?;
    let out = child.wait_with_output()?;
    let v: Value = serde_json::from_slice(&out.stdout)
        .with_context(|| format!("claude failed: {}", String::from_utf8_lossy(&out.stderr)))?;
    if v["is_error"].as_bool() != Some(false) { bail!("claude failed: {}", v["result"]); }
    let text = v["result"].as_str().context("no result")?.trim();
    let text = text.strip_prefix("```").map_or(text, |t| t.split_once('\n').map_or(t, |x| x.1).trim_end_matches('`'));
    Ok(Reply { text: text.trim().into(), cost: v["total_cost_usd"].as_f64().unwrap_or(0.0), seconds: start.elapsed().as_secs_f64() })
}

/// Everything the compiler is allowed to check by itself: validity and the visible examples.
fn check(engine: &Engine, task: &Task, target: Target, path: &Path) -> std::result::Result<Vec<u8>, (&'static str, String)> {
    let wasm = target.assemble(path).map_err(|e| ("invalid", format!("{e:#}")))?;
    let mut runner = Runner::new(engine, true, &wasm, &task.name).map_err(|e| ("invalid", format!("{e:#}")))?;
    for (args, want) in &task.examples {
        let call = show_args(args);
        let (got, _) = runner.call(args).map_err(|e| ("example", format!("Example {call} crashed: {e:#}")))?;
        if &got != want {
            return Err(("example", format!("Example {call}: expected {} and arguments afterwards {}, got {} and {}",
                want.result, show_args(&want.after), got.result, show_args(&got.after))));
        }
    }
    Ok(wasm)
}

/// Compares the module with the Rust reference. Returns (passed, total, first failure).
fn hidden(engine: &Engine, task: &Task, wasm: &[u8], baseline: &[u8]) -> Result<(usize, usize, Option<String>)> {
    let mut reference = Runner::new(engine, true, baseline, &task.name)?;
    let mut subject = Runner::new(engine, true, wasm, &task.name)?;
    let (mut passed, mut first) = (0, None);
    let cases = cases::hidden(&task.name);
    for args in &cases {
        let (want, _) = reference.call(args).context("the reference crashed")?;
        let problem = match subject.call(args) {
            Ok((got, _)) if got == want => { passed += 1; continue }
            Ok((got, _)) if got.result != want.result => format!("returned {} instead of {}", got.result, want.result),
            Ok(_) => "left wrong data in its arguments".into(),
            Err(e) => {
                subject = Runner::new(engine, true, wasm, &task.name)?;
                format!("crashed: {e:#}")
            }
        };
        first.get_or_insert(format!("{}: {problem}", show_args(args)));
    }
    Ok((passed, cases.len(), first))
}

/// Fastest call in seconds, with the two modules interleaved so that noise hits both.
fn bench(engine: &Engine, task: &Task, wasm: &[u8], baseline: &[u8]) -> Result<(f64, f64)> {
    let args = cases::bench(&task.name);
    let mut runners = [Runner::new(engine, false, wasm, &task.name)?, Runner::new(engine, false, baseline, &task.name)?];
    let mut best = [Duration::MAX; 2];
    let start = Instant::now();
    let mut rounds = 0;
    while rounds < 10 || (start.elapsed() < Duration::from_millis(1500) && rounds < 5000) {
        for (r, b) in runners.iter_mut().zip(&mut best) { *b = r.call(&args)?.1.min(*b); }
        rounds += 1;
    }
    Ok((best[0].as_secs_f64(), best[1].as_secs_f64()))
}

/// Compiles one program: ask, check, repair. Answers are kept on disk and reused
/// for as long as the exact same prompt is asked, which is Xion's lockfile in miniature.
fn compile(engine: &Engine, task: &Task, baseline: &[u8], target: Target, model: &str, effort: &str, dir: &Path) -> Result<Value> {
    std::fs::create_dir_all(dir)?;
    let (mut history, mut failure): (Vec<Value>, Option<(String, String)>) = (vec![], None);
    let (mut cost, mut seconds) = (0.0, 0.0);
    for attempt in 1..=MAX_ATTEMPTS {
        let prompt = prompt(target, task, failure.as_ref().map(|(w, p)| (w.as_str(), p.as_str())));
        let mut h = DefaultHasher::new();
        (target.system(), &prompt, model, effort).hash(&mut h);
        let key = format!("{:016x}", h.finish());
        let (wat_path, meta_path) = (dir.join(format!("{attempt}.{}", target.extension())), dir.join(format!("{attempt}.json")));
        let cached = std::fs::read(&meta_path).ok().and_then(|m| serde_json::from_slice::<Value>(&m).ok()).filter(|m| m["key"] == key.as_str());
        let (wat, meta) = match cached {
            Some(meta) => (std::fs::read_to_string(&wat_path)?, meta),
            None => {
                let r = ask(target.system(), model, effort, &prompt)?;
                let meta = json!({"key": key, "cost": r.cost, "seconds": r.seconds});
                std::fs::write(&wat_path, &r.text)?;
                std::fs::write(&meta_path, meta.to_string())?;
                (r.text, meta)
            }
        };
        cost += meta["cost"].as_f64().unwrap_or(0.0);
        seconds += meta["seconds"].as_f64().unwrap_or(0.0);
        match check(engine, task, target, &wat_path) {
            Ok(wasm) => {
                let (passed, total, first) = hidden(engine, task, &wasm, baseline)?;
                return Ok(json!({"task": task.name, "attempts": attempt, "repairs": history, "cost": cost, "seconds": seconds,
                    "wat": wat_path, "passed": passed, "total": total, "failure": first, "correct": passed == total}));
            }
            Err((kind, problem)) => {
                history.push(json!({"kind": kind, "problem": problem}));
                failure = Some((wat, problem));
            }
        }
    }
    Ok(json!({"task": task.name, "attempts": MAX_ATTEMPTS, "repairs": history, "cost": cost, "seconds": seconds, "correct": false, "gave_up": true}))
}

fn main() -> Result<()> {
    let (mut model, mut effort, mut samples, mut jobs, mut only) = ("claude-opus-5-5".to_string(), "medium".to_string(), 1usize, 5usize, None);
    let (mut self_test, mut compare, mut target) = (false, false, Target::Wat);
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        if flag == "--self-test" { self_test = true; continue; }
        if flag == "--compare" { compare = true; continue; }
        if flag == "--rust" { target = Target::Rust; continue; }
        let value = it.next().with_context(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--model" => model = value,
            "--effort" => effort = value,
            "--samples" => samples = value.parse()?,
            "--jobs" => jobs = value.parse()?,
            "--task" => only = Some(value),
            _ => bail!("unknown flag {flag}"),
        }
    }

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let built = Command::new("cargo").args(["build", "--quiet", "--release", "--target", "wasm32-unknown-unknown"])
        .env("RUSTFLAGS", "-Ctarget-feature=+simd128,+bulk-memory").current_dir(root.join("baseline")).status()?;
    if !built.success() { bail!("the baseline does not build"); }
    let baseline = std::fs::read(root.join("baseline/target/wasm32-unknown-unknown/release/baseline.wasm"))?;

    let mut tasks = vec![];
    for entry in std::fs::read_dir(root.join("tasks"))? {
        let path = entry?.path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        if only.as_ref().is_none_or(|o| *o == name) {
            tasks.push(Task::parse(&name, &std::fs::read_to_string(&path)?).with_context(|| name.clone())?);
        }
    }
    tasks.sort_by(|a, b| a.name.cmp(&b.name));

    // The reference has to satisfy the same examples, or the whole experiment is void.
    let safe = engine(true)?;
    for t in &tasks {
        let mut r = Runner::new(&safe, true, &baseline, &t.name)?;
        for (args, want) in &t.examples {
            let got = r.call(args)?.0;
            if &got != want { bail!("the reference for {} fails its own example {}: {got:?}", t.name, show_args(args)); }
        }
        if self_test {
            let (p, n, f) = hidden(&safe, t, &baseline, &baseline)?;
            println!("{:<20} {p}/{n} hidden, in place: {} {}", t.name, t.in_place, f.unwrap_or_default());
            debug_assert!(!t.in_place || !matches!(t.examples[0].0[0], Arg::Num(_)));
        }
    }
    if self_test { return Ok(()); }

    let out_for = |t: Target| root.join("out").join(format!("{model}-{effort}{}", if t == Target::Rust { "-rust" } else { "" }));
    if compare { return compare_targets(&tasks, &out_for(Target::Wat), &out_for(Target::Rust), &out_for(Target::Rust).join("compare.json")); }
    let out = out_for(target);
    let queue = Mutex::new((1..=samples).flat_map(|s| tasks.iter().map(move |t| (s, t))).collect::<Vec<_>>());
    let results = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let Some((sample, task)) = queue.lock().unwrap().pop() else { return };
                let dir = out.join(format!("sample-{sample}")).join(&task.name);
                let mut r = compile(&safe, task, &baseline, target, &model, &effort, &dir)
                    .unwrap_or_else(|e| json!({"task": task.name, "error": format!("{e:#}")}));
                r["sample"] = json!(sample);
                eprintln!("done {} #{sample}: correct={} attempts={} {}", task.name, r["correct"], r["attempts"], r["error"].as_str().unwrap_or(""));
                results.lock().unwrap().push(r);
            });
        }
    });

    // Benchmarks run alone, after all the parallel work.
    let fast = engine(false)?;
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| (r["task"].as_str().unwrap().to_string(), r["sample"].as_u64()));
    for r in results.iter_mut().filter(|r| r["correct"] == true) {
        let task = tasks.iter().find(|t| r["task"] == t.name.as_str()).unwrap();
        let wasm = target.assemble(Path::new(r["wat"].as_str().unwrap()))?;
        let (llm, rust) = bench(&fast, task, &wasm, &baseline)?;
        r["llm_us"] = json!(llm * 1e6);
        r["rust_us"] = json!(rust * 1e6);
    }
    report(&results, &out)
}

/// Times the model's WAT directly against the model's Rust, on the programs both got right.
fn compare_targets(tasks: &[Task], wat: &Path, rust: &Path, save: &Path) -> Result<()> {
    let load = |dir: &Path| -> Result<Vec<Value>> { Ok(serde_json::from_slice(&std::fs::read(dir.join("results.json"))?)?) };
    let (wat, rust) = (load(wat)?, load(rust)?);
    let fast = engine(false)?;
    let (mut rows, mut logs) = (vec![], vec![]);
    println!("{:<20} {:>11} {:>11} {:>14}", "task", "WAT us", "Rust us", "WAT advantage");
    for task in tasks {
        let find = |all: &[Value]| all.iter().find(|r| r["task"] == task.name.as_str() && r["correct"] == true).map(|r| r["wat"].as_str().unwrap().to_string());
        let (Some(a), Some(b)) = (find(&wat), find(&rust)) else { println!("{:<20} not correct in both", task.name); continue };
        let (a, b) = bench(&fast, task, &Target::Wat.assemble(Path::new(&a))?, &Target::Rust.assemble(Path::new(&b))?)?;
        let (a, b) = (a * 1e6, b * 1e6);
        let long = a.max(b) >= 5.0; // call overhead dominates below that
        if long { logs.push((b / a).ln()); }
        println!("{:<20} {a:>11.2} {b:>11.2} {:>13.2}x{}", task.name, b / a, if long { "" } else { "  (too short)" });
        rows.push(json!({"task": task.name, "wat_us": a, "rust_us": b, "long_enough": long}));
    }
    logs.sort_by(f64::total_cmp);
    let n = logs.len();
    if n > 0 {
        let wins = |f: &dyn Fn(f64) -> bool| logs.iter().filter(|l| f(l.exp())).count();
        println!("\nWAT faster by over 10%: {}, Rust faster by over 10%: {}, close: {}", wins(&|x| x > 1.1), wins(&|x| x < 1.0 / 1.1), wins(&|x| (1.0 / 1.1..=1.1).contains(&x)));
        println!("median {:.2}x, geometric mean {:.2}x over {n} programs", ((logs[(n - 1) / 2] + logs[n / 2]) / 2.0).exp(), (logs.iter().sum::<f64>() / n as f64).exp());
    }
    Ok(std::fs::write(save, serde_json::to_string_pretty(&rows)?)?)
}

fn report(results: &[Value], out: &Path) -> Result<()> {
    println!("\n{:<20} {:>8} {:>12} {:>11} {:>11} {:>9}", "task", "attempts", "hidden", "LLM us", "Rust us", "speedup");
    let mut logs = vec![];
    for r in results {
        let name = r["task"].as_str().unwrap();
        if let Some(e) = r["error"].as_str() { println!("{name:<20} ERROR {e}"); continue; }
        let hidden = if r["gave_up"] == true { "gave up".into() } else { format!("{}/{}", r["passed"], r["total"]) };
        print!("{name:<20} {:>8} {hidden:>12}", r["attempts"].to_string());
        if let (Some(a), Some(b)) = (r["llm_us"].as_f64(), r["rust_us"].as_f64()) {
            print!(" {a:>11.2} {b:>11.2} {:>8.2}x", b / a);
            // Below 5 us the call overhead dominates, so the ratio says nothing.
            if b >= 5.0 { logs.push((b / a).ln()); }
        }
        println!();
        if let Some(f) = r["failure"].as_str() { println!("    SILENT BUG {f}"); }
    }
    let ran: Vec<_> = results.iter().filter(|r| r["error"].is_null()).collect();
    let count = |f: &dyn Fn(&Value) -> bool| ran.iter().filter(|r| f(r)).count();
    let sum = |k: &str| ran.iter().filter_map(|r| r[k].as_f64()).sum::<f64>();
    let n = ran.len();
    println!("\naccepted on the first attempt   {}/{n}", count(&|r| r["attempts"] == 1 && r["gave_up"].is_null()));
    println!("correct on the first attempt    {}/{n}", count(&|r| r["attempts"] == 1 && r["correct"] == true));
    println!("correct after repairs           {}/{n}", count(&|r| r["correct"] == true));
    println!("silent bugs                     {}/{n}", count(&|r| r["correct"] == false && r["gave_up"].is_null()));
    println!("errors outside the experiment   {}", results.len() - n);
    if !logs.is_empty() {
        println!("geometric mean speedup          {:.2}x over {} programs", (logs.iter().sum::<f64>() / logs.len() as f64).exp(), logs.len());
    }
    println!("model time {:.0} s, list price ${:.2}", sum("seconds"), sum("cost"));
    std::fs::write(out.join("results.json"), serde_json::to_string_pretty(results)?)?;
    Ok(())
}
