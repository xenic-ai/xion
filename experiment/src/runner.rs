//! Runs one exported function of a sandboxed Wasm module.
use crate::task::{Arg, Outcome};
use anyhow::{Context, Result, anyhow};
use std::time::{Duration, Instant};
use wasmtime::{Config, Engine, Instance, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, Val};

pub const TICK: Duration = Duration::from_millis(100);
const DEADLINE_TICKS: u64 = 100; // 10 s per call

/// `limited` engines interrupt endless loops; the benchmark engine skips that overhead.
pub fn engine(limited: bool) -> Result<Engine> {
    let mut config = Config::new();
    config.epoch_interruption(limited);
    let engine = Engine::new(&config).map_err(|e| anyhow!("{e:#}"))?;
    if limited {
        let engine = engine.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(TICK);
            engine.increment_epoch();
        });
    }
    Ok(engine)
}

pub struct Runner {
    store: Store<StoreLimits>,
    func: wasmtime::Func,
    memory: Memory,
    base: usize,
    capacity: usize,
    limited: bool,
}

impl Runner {
    pub fn new(engine: &Engine, limited: bool, wasm: &[u8], name: &str) -> Result<Runner> {
        let module = Module::new(engine, wasm).map_err(|e| anyhow!("{e:#}"))?;
        let mut store = Store::new(engine, StoreLimitsBuilder::new().memory_size(1 << 30).build());
        store.limiter(|l| l);
        if limited { store.set_epoch_deadline(DEADLINE_TICKS); }
        // No imports are offered, so the module cannot reach anything outside itself.
        let instance = Instance::new(&mut store, &module, &[]).map_err(|e| anyhow!("{e:#}"))?;
        let func = instance.get_func(&mut store, name).with_context(|| format!("no exported function \"{name}\""))?;
        let memory = instance.get_memory(&mut store, "memory").context("no exported memory \"memory\"")?;
        Ok(Runner { store, func, memory, base: 0, capacity: 0, limited })
    }

    /// Returns the outcome and the time spent inside the function.
    pub fn call(&mut self, args: &[Arg]) -> Result<(Outcome, Duration)> {
        let size = |a: &Arg| match a { Arg::Num(_) => 0, Arg::List(v) => v.len() * 8, Arg::Text(t) => t.len() };
        let need: usize = args.iter().map(|a| size(a).next_multiple_of(16) + 16).sum();
        if need > self.capacity {
            let pages = need.div_ceil(65536).max(16);
            let old = self.memory.grow(&mut self.store, pages as u64).map_err(|e| anyhow!("{e:#}"))?;
            (self.base, self.capacity) = (old as usize * 65536, pages * 65536);
        }

        let mut vals = vec![];
        let mut at = self.base;
        let data = self.memory.data_mut(&mut self.store);
        for a in args {
            let len = match a {
                Arg::Num(n) => { vals.push(Val::I64(*n)); continue }
                Arg::List(v) => {
                    for (d, x) in data[at..].chunks_exact_mut(8).zip(v) { d.copy_from_slice(&x.to_le_bytes()); }
                    v.len()
                }
                Arg::Text(t) => { data[at..at + t.len()].copy_from_slice(t); t.len() }
            };
            vals.extend([Val::I32(at as i32), Val::I32(len as i32)]);
            at += size(a).next_multiple_of(16) + 16;
        }

        if self.limited { self.store.set_epoch_deadline(DEADLINE_TICKS); }
        let mut out = [Val::I64(0)];
        let start = Instant::now();
        self.func.call(&mut self.store, &vals, &mut out).map_err(|e| anyhow!("{}", e.root_cause()))?;
        let elapsed = start.elapsed();

        let data = self.memory.data(&self.store);
        let mut at = self.base;
        let after = args.iter().map(|a| {
            let end = at + size(a);
            let bytes = &data[at..end];
            let now = match a {
                Arg::Num(n) => return Arg::Num(*n),
                Arg::List(_) => Arg::List(bytes.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect()),
                Arg::Text(_) => Arg::Text(bytes.to_vec()),
            };
            at += size(a).next_multiple_of(16) + 16;
            now
        }).collect();
        Ok((Outcome { result: out[0].i64().context("the result is not an i64")?, after }, elapsed))
    }
}
