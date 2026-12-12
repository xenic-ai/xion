//! The actual compiler: Claude, called through the `claude` CLI with all tools turned off.
use crate::source::{Expected, Program, Value};
use anyhow::{Context, Result, bail};
use serde_json::Value as Json;
use std::io::Write;
use std::process::{Command, Stdio};

pub const SYSTEM: &str = "\
You are the compiler of Xion, a programming language written in plain English. \
You translate a Xion program into one WebAssembly module in the text format (WAT).

Output only the module, starting with `(module`. No explanations and no markdown.

The language:
- `---` separates sections. `Use files` adds functions from other files, which are included below. \
A function starts with a sentence that is not indented, and the indented lines are its body. \
Functions don't need names: the text may refer to them in any clear way, such as \"the function you've created\".
- Numbers are signed 64-bit integers that wrap around, unless the text asks for something else, such as fractions.
- Printing a value writes it followed by a newline, unless the text says otherwise. Texts are UTF-8 and are printed without quotes, \
numbers in decimal.
- The examples are part of the program. The code must satisfy them, but also every other input the text allows.
- Printing, reading input and keys, time, waiting and random numbers come from the Standard Library and need `Import Standard Library`.

Compile errors:
If the program cannot be compiled faithfully, do not guess and do not output a module. Output one line per problem instead, in the form \
`error: FILE:LINE: what is wrong and what the author should write`. Do this when a sentence has several reasonable readings that make the program \
behave differently, when something it refers to doesn't exist, when an example contradicts the text, \
or when it needs something that isn't available, such as files or the network. \
Don't be pedantic: if there is one sensible reading, or the difference doesn't show in the program's behaviour, just compile it.

The module:
- Export a memory called \"memory\" with no maximum. Export main as \"_start\", with no parameters and no results.
- If the Standard Library is imported, you may import these functions from \"wasi_snapshot_preview1\", and nothing else: \
fd_write (descriptors 1 and 2), fd_read (descriptor 0), random_get and clock_time_get (clock 0 is the real time, clock 1 is monotonic). \
There are also two functions in \"xion\": \
read_key (param i64) (result i32) waits for a single key, without Enter and without showing it, for at most the given number of milliseconds \
(0 doesn't wait, a negative number waits forever), and returns 0 if there was none, -1 at the end of the input (then it returns at once, \
so don't rely on it for timing), -2 for the up arrow, -3 down, -4 right, -5 left, and the Unicode code point for other keys, \
such as 10 for Enter, 27 for Escape and 127 for Backspace; \
and sleep (param i64) waits for the given number of milliseconds. \
Without the Standard Library the module must have no imports. \
Every call is slow, so collect output in a buffer, but always write it out before reading input or keys, before waiting and before main returns. \
The terminal understands ANSI escape codes. To redraw a screen without flicker, write the whole frame at once: move the cursor to the top, \
overwrite the old content and clear what is left. You may hide the cursor, but don't switch to the alternate screen. \
When keys matter between frames of a game, keep the frame rate steady no matter how many keys are pressed. \
A read can return less than a whole line or more than one line, and 0 bytes means the end of the input.
- Some functions also have to be exported for testing, under the exact signatures given with the program. \
There, a list of numbers is a pointer to consecutive little-endian i64 values and an element count, and a text is a pointer to bytes and a byte length. \
A position or another group such as (2, 1) is passed as separate i64 values, and a list of them, such as [(2, 1), (1, 1)], \
is a pointer to all the numbers one after another and the count of groups, here 2. \
If such a function prints something, the exported version must also write its output out before it returns, so it may be a thin wrapper. \
They may be called many times, in any order, without main having run.
- Arguments of exported functions live outside your initial memory pages. If you need more room than your initial pages, use memory.grow \
and use only the pages it gives you.
- The target supports fixed-width SIMD, bulk memory, sign extension, multi-value and tail calls.

Correctness comes first. Then make the program as fast as you can. You may pick better algorithms than the text suggests, \
as long as the behaviour is the same.";

/// What the LLM is asked to compile. It is also what the lock file is keyed on.
pub fn request(program: &Program) -> String {
    let mut text = program.listing.clone();
    let kind = |v: &Value| match v {
        Value::Number(_) => "i64".to_string(),
        Value::Group(g) => vec!["i64"; g.len()].join(" "),
        Value::List { .. } | Value::Text(_) => "i32 i32".to_string(),
    };
    for (name, function) in program.tested() {
        let example = &function.examples[0];
        let params: String = example.args.iter().map(|a| format!(" (param {})", kind(a))).collect();
        let result = match &example.expected {
            Expected::Gives(v) => format!(" (result {})", kind(v)),
            Expected::Becomes(_) | Expected::Prints(_) => String::new(),
        };
        text += &format!("Export the function in {} as (func (export \"{name}\"){params}{result})\n", function.place);
    }
    text
}

pub enum Answer {
    Module(String),
    Errors(String),
}

pub fn compile(model: &str, effort: &str, request: &str, failure: Option<(&str, &str)>) -> Result<Answer> {
    let mut prompt = request.to_string();
    if let Some((wat, problem)) = failure {
        prompt += &format!("\nYour previous output:\n\n{wat}\n\nIt was rejected:\n{problem}\n\nOutput the corrected module.\n");
    }
    let mut child = Command::new("claude")
        .args(["-p", "--model", model, "--effort", effort, "--tools", "", "--safe-mode", "--strict-mcp-config"])
        .args(["--no-session-persistence", "--output-format", "json", "--system-prompt", SYSTEM])
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().context("cannot start the `claude` CLI. Is Claude Code installed?")?;
    child.stdin.take().context("no stdin")?.write_all(prompt.as_bytes())?;
    let output = child.wait_with_output()?;
    let reply: Json = serde_json::from_slice(&output.stdout)
        .with_context(|| format!("the `claude` CLI failed: {}", String::from_utf8_lossy(&output.stderr).trim()))?;
    let text = reply["result"].as_str().unwrap_or_default().trim();
    if reply["is_error"] != false { bail!("the `claude` CLI failed: {text}"); }
    read_answer(text)
}

fn read_answer(text: &str) -> Result<Answer> {
    let text = text.strip_prefix("```").and_then(|t| t.split_once('\n')).map_or(text, |(_, t)| t.trim_end().trim_end_matches('`'));
    if text.starts_with("error:") { return Ok(Answer::Errors(text.trim().into())); }
    if text.starts_with('(') || text.starts_with(";;") { return Ok(Answer::Module(text.trim().into())); }
    bail!("the LLM returned neither a module nor a compile error:\n{text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_answers() {
        assert!(matches!(read_answer("```wat\n(module)\n```").unwrap(), Answer::Module(m) if m == "(module)"));
        assert!(matches!(read_answer("error: a.xi:1: what?").unwrap(), Answer::Errors(_)));
        assert!(read_answer("Sure! Here you go").is_err());
    }
}
