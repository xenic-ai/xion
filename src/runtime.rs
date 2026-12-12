//! Runs compiled programs in a sandbox. The only things a program can reach are
//! standard input, standard output, standard error, the clock and random numbers.
use crate::source::{Example, Expected, Program, Value, visible};
use crate::terminal::{self, Input};
use anyhow::{Context, Result, anyhow, bail};
use std::io::Write;
use std::time::{Duration, Instant, SystemTime};
use wasmtime::{Caller, Config, Engine, Extern, Instance, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Val};

const EXAMPLE_SECONDS: u64 = 10;
const EXAMPLE_OUTPUT: usize = 1 << 24;
// WASI error numbers.
const OK: i32 = 0;
const BAD_FILE: i32 = 8;
const FAULT: i32 = 21;
const BAD_ARGUMENT: i32 = 28;
const IO: i32 = 29;

struct Host {
    /// Examples get no input, and their output is only collected.
    silent: bool,
    printed: Vec<u8>,
    input: Input,
    started: Instant,
    limits: StoreLimits,
}

fn wasm_error(e: wasmtime::Error) -> anyhow::Error { anyhow!("{e:#}") }

fn memory<'a>(caller: &'a mut Caller<Host>) -> Option<&'a mut [u8]> {
    match caller.get_export("memory") {
        Some(Extern::Memory(m)) => Some(m.data_mut(caller)),
        _ => None,
    }
}

fn slice(data: &mut [u8], at: u32, len: u32) -> Option<&mut [u8]> {
    data.get_mut(at as usize..(at as usize).checked_add(len as usize)?)
}

fn word(data: &mut [u8], at: u32) -> Option<u32> {
    Some(u32::from_le_bytes(slice(data, at, 4)?.try_into().ok()?))
}

/// Walks a WASI buffer list, calls `each` on every buffer until one is not used up, and stores the total.
fn buffers(caller: &mut Caller<Host>, list: i32, count: i32, total_at: i32, mut each: impl FnMut(&mut [u8]) -> std::io::Result<usize>) -> i32 {
    let Some(data) = memory(caller) else { return FAULT };
    let mut total = 0u32;
    for i in 0..count as u32 {
        let entry = (list as u32).wrapping_add(i.wrapping_mul(8));
        let (Some(at), Some(len)) = (word(data, entry), word(data, entry.wrapping_add(4))) else { return FAULT };
        let Some(buffer) = slice(data, at, len) else { return FAULT };
        match each(buffer) {
            Ok(n) => { total = total.wrapping_add(n as u32); if n < len as usize { break } }
            Err(_) => return IO,
        }
    }
    match slice(data, total_at as u32, 4) {
        Some(out) => { out.copy_from_slice(&total.to_le_bytes()); OK }
        None => FAULT,
    }
}

fn fd_write(mut caller: Caller<Host>, fd: i32, list: i32, count: i32, written: i32) -> i32 {
    let silent = caller.data().silent;
    if fd != 1 && fd != 2 { return BAD_FILE; }
    let mut printed = std::mem::take(&mut caller.data_mut().printed);
    let code = buffers(&mut caller, list, count, written, |b| {
        match (silent, fd) {
            (false, 1) => std::io::stdout().write_all(b)?,
            (false, _) => std::io::stderr().write_all(b)?,
            (true, 1) if printed.len() + b.len() > EXAMPLE_OUTPUT => return Err(std::io::ErrorKind::StorageFull.into()),
            (true, 1) => printed.extend_from_slice(b),
            (true, _) => {}
        }
        Ok(b.len())
    });
    caller.data_mut().printed = printed;
    if !silent && std::io::stdout().flush().is_err() { return IO; }
    code
}

fn fd_read(mut caller: Caller<Host>, fd: i32, list: i32, count: i32, read: i32) -> i32 {
    let silent = caller.data().silent;
    if fd != 0 { return BAD_FILE; }
    let mut input = std::mem::take(&mut caller.data_mut().input);
    let code = buffers(&mut caller, list, count, read, |b| if silent { Ok(0) } else { input.read(b) });
    caller.data_mut().input = input;
    code
}

fn random_get(mut caller: Caller<Host>, at: i32, len: i32) -> i32 {
    match memory(&mut caller).and_then(|m| slice(m, at as u32, len as u32)) {
        Some(b) => if getrandom::fill(b).is_ok() { OK } else { IO },
        None => FAULT,
    }
}

/// Clock 0 is the real time and clock 1 only ever goes forward, both in nanoseconds.
fn clock_time_get(mut caller: Caller<Host>, clock: i32, _precision: i64, at: i32) -> i32 {
    let time = match clock {
        0 => SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default(),
        1 => caller.data().started.elapsed(),
        _ => return BAD_ARGUMENT,
    };
    match memory(&mut caller).and_then(|m| slice(m, at as u32, 8)) {
        Some(b) => { b.copy_from_slice(&(time.as_nanos() as u64).to_le_bytes()); OK }
        None => FAULT,
    }
}

// WASI knows nothing about keys, so these two are Xion's own. Examples never wait.
fn read_key(mut caller: Caller<Host>, milliseconds: i64) -> i32 {
    let host = caller.data_mut();
    if host.silent { return terminal::END; }
    host.input.key(milliseconds).unwrap_or(terminal::END)
}

fn sleep(caller: Caller<Host>, milliseconds: i64) {
    if !caller.data().silent { std::thread::sleep(Duration::from_millis(milliseconds.max(0) as u64)); }
}

fn instantiate(engine: &Engine, wasm: &[u8], standard_library: bool, silent: bool) -> Result<(Store<Host>, Instance)> {
    let module = Module::new(engine, wasm).map_err(wasm_error)?;
    let mut linker = Linker::new(engine);
    if standard_library {
        const WASI: &str = "wasi_snapshot_preview1";
        linker.func_wrap(WASI, "fd_write", fd_write).map_err(wasm_error)?;
        linker.func_wrap(WASI, "fd_read", fd_read).map_err(wasm_error)?;
        linker.func_wrap(WASI, "random_get", random_get).map_err(wasm_error)?;
        linker.func_wrap(WASI, "clock_time_get", clock_time_get).map_err(wasm_error)?;
        linker.func_wrap("xion", "read_key", read_key).map_err(wasm_error)?;
        linker.func_wrap("xion", "sleep", sleep).map_err(wasm_error)?;
    }
    let limit = if silent { 1 << 30 } else { 1 << 32 };
    let mut store = Store::new(engine, Host { silent, printed: vec![], input: Input::default(), started: Instant::now(), limits: StoreLimitsBuilder::new().memory_size(limit).build() });
    store.limiter(|h| &mut h.limits);
    if silent { store.set_epoch_deadline(EXAMPLE_SECONDS); }
    let instance = linker.instantiate(&mut store, &module).map_err(wasm_error)?;
    Ok((store, instance))
}

/// Runs the program for real.
pub fn run(wasm: &[u8], standard_library: bool) -> Result<()> {
    let (mut store, instance) = instantiate(&Engine::default(), wasm, standard_library, false)?;
    let start = instance.get_typed_func::<(), ()>(&mut store, "_start").map_err(wasm_error)?;
    let result = start.call(&mut store, ());
    terminal::restore();
    result.map_err(|e| anyhow!("the program crashed: {}", e.root_cause()))
}

/// Everything that can be verified without running main. The error is written for the LLM.
pub fn check(program: &Program, wat: &str) -> Result<Vec<u8>> {
    let wasm = wat::parse_str(wat).map_err(|e| anyhow!("The module does not parse: {e}"))?;
    let mut config = Config::new();
    config.epoch_interruption(true);
    let engine = Engine::new(&config).map_err(wasm_error)?;
    let ticking = engine.weak();
    std::thread::spawn(move || while let Some(engine) = ticking.upgrade() {
        engine.increment_epoch();
        drop(engine);
        std::thread::sleep(Duration::from_secs(1));
    });

    let (mut store, instance) = instantiate(&engine, &wasm, program.standard_library, true)?;
    instance.get_typed_func::<(), ()>(&mut store, "_start")
        .map_err(|e| anyhow!("main must be exported as \"_start\", without parameters and results: {e:#}"))?;
    instance.get_memory(&mut store, "memory").context("There is no exported memory called \"memory\"")?;
    for (name, function) in program.tested() {
        for example in &function.examples {
            check_example(&mut store, &instance, &name, example)
                .with_context(|| format!("The example in {} failed", example.place))?;
        }
    }
    Ok(wasm)
}

fn check_example(store: &mut Store<Host>, instance: &Instance, name: &str, example: &Example) -> Result<()> {
    let func = instance.get_func(&mut *store, name).with_context(|| format!("no exported function \"{name}\""))?;
    let memory = instance.get_memory(&mut *store, "memory").context("no memory")?;

    // Arguments live in fresh pages that the program doesn't know about.
    let bytes: Vec<Vec<u8>> = example.args.iter().map(|a| match a {
        Value::Number(_) | Value::Group(_) => vec![],
        Value::List { items, .. } => items.iter().flat_map(|x| x.to_le_bytes()).collect(),
        Value::Text(t) => t.clone(),
    }).collect();
    let size: usize = bytes.iter().map(|b| b.len().next_multiple_of(16)).sum();
    let first = memory.grow(&mut *store, (size / 65536 + 1) as u64).map_err(wasm_error)? as usize * 65536;
    let mut at = first;
    let mut params = vec![];
    for (arg, bytes) in example.args.iter().zip(&bytes) {
        match arg {
            Value::Number(n) => params.push(Val::I64(*n)),
            Value::Group(g) => params.extend(g.iter().map(|n| Val::I64(*n))),
            Value::List { .. } | Value::Text(_) => {
                memory.write(&mut *store, at, bytes)?;
                params.extend([Val::I32(at as i32), Val::I32(arg.count() as i32)]);
                at += bytes.len().next_multiple_of(16);
            }
        }
    }

    let mut results = match &example.expected {
        Expected::Becomes(_) | Expected::Prints(_) => vec![],
        Expected::Gives(Value::Number(_)) => vec![Val::I64(0)],
        Expected::Gives(Value::Group(g)) => vec![Val::I64(0); g.len()],
        Expected::Gives(_) => vec![Val::I32(0); 2],
    };
    store.data_mut().printed.clear();
    store.set_epoch_deadline(EXAMPLE_SECONDS);
    func.call(&mut *store, &params, &mut results).map_err(|e| anyhow!("it crashed or ran for too long: {}", e.root_cause()))?;

    let read = |like: &Value, at: usize, count: usize| -> Result<Value> {
        let len = match like { Value::List { width, .. } => count.saturating_mul(8 * width), _ => count };
        let b = memory.data(&*store).get(at..at.saturating_add(len)).context("the result points outside the memory")?;
        Ok(match like {
            Value::List { width, .. } => Value::List {
                width: *width,
                items: b.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect(),
            },
            _ => Value::Text(b.to_vec()),
        })
    };
    let (want, got) = match &example.expected {
        Expected::Prints(want) => {
            let got = visible(&String::from_utf8_lossy(&store.data().printed));
            if *want != got { bail!("it should print:\n{want}\nbut it printed:\n{got}"); }
            return Ok(());
        }
        Expected::Gives(want @ Value::Number(_)) => (want, Value::Number(results[0].unwrap_i64())),
        Expected::Gives(want @ Value::Group(_)) => (want, Value::Group(results.iter().map(Val::unwrap_i64).collect())),
        Expected::Gives(want) => (want, read(want, results[0].unwrap_i32() as u32 as usize, results[1].unwrap_i32() as u32 as usize)?),
        Expected::Becomes(want) => (want, read(want, first, want.count())?),
    };
    if *want != got { bail!("expected {want}, got {got}"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAT: &str = r#"(module
      (memory (export "memory") 1)
      (data (i32.const 8) "hi")
      (func (export "_start"))
      (func (export "f1") (param i64 i64) (result i64) (i64.add (local.get 0) (local.get 1)))
      (func (export "f2") (param i32 i32) (result i32 i32) (i32.const 8) (i32.const 2))
      (func (export "f3") (param i32 i32) (i64.store (local.get 0) (i64.const 7))))"#;

    const PRINTING: &str = r#"(module
      (import "wasi_snapshot_preview1" "fd_write" (func $w (param i32 i32 i32 i32) (result i32)))
      (memory (export "memory") 1)
      (data (i32.const 0) "\10\00\00\00\06\00\00\00") (data (i32.const 16) "ab \0acd")
      (func (export "_start"))
      (func (export "f1") (param i64) (drop (call $w (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8))))
      (func (export "f2") (param i32 i32 i64 i64) (result i64 i64)
        (i64.load offset=16 (local.get 0)) (i64.add (local.get 3) (i64.extend_i32_u (local.get 1)))))"#;

    fn check_with(examples: &str, wat: &str) -> Result<Vec<u8>> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("xion-test-{}-{n}.xi", std::process::id()));
        std::fs::write(&path, format!("{examples}\nCreate a function called main.\n    Do nothing.\n"))?;
        let program = Program::load(&path);
        std::fs::remove_file(&path)?;
        check(&program?, wat)
    }

    #[test]
    fn accepts_passing_examples() {
        check_with("A.\nExample: 4, 5 gives 9.\nB.\nExample: \"x\" gives \"hi\".\nC.\nExample: [1, 2] becomes [7, 2].", WAT).unwrap();
    }

    #[test]
    fn checks_output_and_positions() {
        let std = "Import Standard Library\n";
        let positions = "B.\nExample: [(1, 2), (3, 4)], (5, 6) gives (3, 8).";
        check_with(&format!("{std}A.\nExample: 1 prints\n  ab\n  cd\nExample: 2 prints \"ab\\ncd\".\n{positions}"), PRINTING).unwrap();
        let e = check_with(&format!("{std}A.\nExample: 1 prints \"x\"."), PRINTING).unwrap_err();
        assert!(format!("{e:#}").contains("but it printed:\nab\ncd"), "{e:#}");
        let e = check_with("A.\nExample: 1 prints \"x\".", PRINTING).unwrap_err();
        assert!(e.to_string().ends_with("printing needs `Import Standard Library`"), "{e}");
    }

    #[test]
    fn rejects_bad_modules() {
        for (examples, wat, want) in [
            ("A.\nExample: 4, 5 gives 8.", WAT, "expected 8, got 9"),
            ("", "(module", "does not parse"),
            ("", "(module (memory (export \"memory\") 1))", "_start"),
            ("", "(module (import \"wasi_snapshot_preview1\" \"fd_write\" (func (param i32 i32 i32 i32) (result i32))))", "unknown import"),
            ("A.\nExample: gives 1.", "(module (memory (export \"memory\") 1) (func (export \"_start\")) (func (export \"f1\") (result i64) (loop (br 0)) (i64.const 1)))", "too long"),
        ] {
            let e = format!("{:#}", check_with(examples, wat).unwrap_err());
            assert!(e.contains(want), "{e}");
        }
    }
}
