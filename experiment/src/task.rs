//! Parses `.xi` files. The signature is inferred from the examples.
use anyhow::{Context, Result, bail};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Num(i64),
    List(Vec<i64>),
    Text(Vec<u8>),
}

impl Arg {
    fn from_json(v: &Value) -> Result<Arg> {
        Ok(match v {
            Value::Number(n) => Arg::Num(n.as_i64().context("number does not fit in 64 bits")?),
            Value::String(s) => Arg::Text(s.as_bytes().to_vec()),
            Value::Array(a) => Arg::List(
                a.iter().map(|x| x.as_i64().context("lists may only hold numbers")).collect::<Result<_>>()?,
            ),
            _ => bail!("unsupported value {v}"),
        })
    }

    pub fn show(&self) -> String {
        let s = match self {
            Arg::Num(n) => n.to_string(),
            Arg::List(v) => format!("{v:?}"),
            Arg::Text(t) => format!("{:?}", String::from_utf8_lossy(t)),
        };
        if s.chars().count() > 200 { s.chars().take(200).collect::<String>() + "..." } else { s }
    }
}

pub fn show_args(args: &[Arg]) -> String {
    args.iter().map(Arg::show).collect::<Vec<_>>().join(", ")
}

/// What a call leaves behind: the returned number and every argument afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub result: i64,
    pub after: Vec<Arg>,
}

pub struct Task {
    pub name: String,
    pub source: String,
    pub examples: Vec<(Vec<Arg>, Outcome)>,
    /// The function edits its first argument instead of returning a number.
    pub in_place: bool,
}

impl Task {
    pub fn parse(name: &str, source: &str) -> Result<Task> {
        let mut examples = vec![];
        let mut in_place = false;
        for line in source.lines().filter_map(|l| l.strip_prefix("Example: ")) {
            let line = line.strip_suffix('.').context("an example must end with a dot")?;
            let (args, expected, edits) = if let Some((a, e)) = line.split_once(" becomes ") {
                (a, e, true)
            } else {
                let (a, e) = line.split_once(" gives ").context("an example needs `gives` or `becomes`")?;
                (a, e, false)
            };
            in_place = edits;
            let args: Vec<Arg> = serde_json::from_str::<Vec<Value>>(&format!("[{args}]"))?
                .iter().map(Arg::from_json).collect::<Result<_>>()?;
            let expected = Arg::from_json(&serde_json::from_str(expected)?)?;
            let outcome = if edits {
                let mut after = args.clone();
                after[0] = expected;
                Outcome { result: 0, after }
            } else {
                let Arg::Num(result) = expected else { bail!("`gives` must be followed by a number") };
                Outcome { result, after: args.clone() }
            };
            examples.push((args, outcome));
        }
        if examples.is_empty() { bail!("{name}: no examples, so the signature is unknown"); }
        Ok(Task { name: name.into(), source: source.into(), examples, in_place })
    }

    pub fn rust_signature(&self) -> String {
        let params: Vec<_> = self.examples[0].0.iter().enumerate().map(|(i, a)| {
            let pointer = if self.in_place && i == 0 { "*mut" } else { "*const" };
            match a {
                Arg::Num(_) => format!("n{i}: i64"),
                Arg::List(_) => format!("p{i}: {pointer} i64, len{i}: usize"),
                Arg::Text(_) => format!("p{i}: {pointer} u8, len{i}: usize"),
            }
        }).collect();
        format!("#[unsafe(no_mangle)] pub unsafe extern \"C\" fn {}({}) -> i64", self.name, params.join(", "))
    }

    pub fn signature(&self) -> String {
        let params: Vec<_> = self.examples[0].0.iter().map(|a| match a {
            Arg::Num(_) => "(param i64)",
            Arg::List(_) => "(param i32 i32) (; list: pointer, element count ;)",
            Arg::Text(_) => "(param i32 i32) (; text: pointer, byte length ;)",
        }).collect();
        format!("(func (export \"{}\") {} (result i64))", self.name, params.join(" "))
    }
}
