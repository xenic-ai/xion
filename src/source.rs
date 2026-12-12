//! Reads `.xi` files. Only the skeleton is parsed here: sections, imports, functions
//! and examples. What the sentences mean is for the LLM to work out.
use anyhow::{Context, Result, bail};
use std::fmt::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(i64),
    /// A few numbers that belong together, such as the position (2, 1).
    Group(Vec<i64>),
    /// Numbers when the width is 1, otherwise groups of that many numbers, one after another.
    List { width: usize, items: Vec<i64> },
    Text(Vec<u8>),
}

impl Value {
    fn same_type(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(_), Value::Number(_)) | (Value::Text(_), Value::Text(_)) => true,
            (Value::Group(a), Value::Group(b)) => a.len() == b.len(),
            // An empty list fits every list.
            (Value::List { width: a, items: x }, Value::List { width: b, items: y }) => a == b || x.is_empty() || y.is_empty(),
            _ => false,
        }
    }

    /// The number of elements in a list or bytes in a text.
    pub fn count(&self) -> usize {
        match self {
            Value::List { width, items } => items.len() / width,
            Value::Text(t) => t.len(),
            Value::Number(_) | Value::Group(_) => 0,
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let join = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
        match self {
            Value::Number(n) => write!(f, "{n}"),
            Value::Group(v) => write!(f, "({})", join(v)),
            Value::List { width: 1, items } => write!(f, "[{}]", join(items)),
            Value::List { width, items } => {
                let groups: Vec<_> = items.chunks(*width).map(|g| format!("({})", join(g))).collect();
                write!(f, "[{}]", groups.join(", "))
            }
            Value::Text(t) => write!(f, "{:?}", String::from_utf8_lossy(t)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expected {
    Gives(Value),
    /// The first argument is edited in place.
    Becomes(Value),
    /// What appears on the screen, in the form returned by `visible`.
    Prints(String),
}

/// Spaces at the ends of lines and empty lines at the end can't be seen, so examples don't depend on them.
pub fn visible(text: &str) -> String {
    text.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim_end().to_string()
}

#[derive(Debug)]
pub struct Example {
    pub place: String,
    pub args: Vec<Value>,
    pub expected: Expected,
}

#[derive(Debug)]
pub struct Function {
    pub place: String,
    pub is_main: bool,
    pub examples: Vec<Example>,
}

#[derive(Debug, Default)]
pub struct Program {
    /// Every file with numbered lines, the way the LLM sees it.
    pub listing: String,
    pub standard_library: bool,
    pub functions: Vec<Function>,
    files: Vec<PathBuf>,
}

impl Program {
    pub fn load(path: &Path) -> Result<Program> {
        let mut program = Program::default();
        program.add_file(path)?;
        match program.functions.iter().filter(|f| f.is_main).count() {
            0 => bail!("{}: there is no function called main", path.display()),
            1 => {}
            _ => bail!("{}: there is more than one function called main", path.display()),
        }
        let prints = |e: &&Example| matches!(e.expected, Expected::Prints(_));
        if let Some(e) = program.functions.iter().flat_map(|f| &f.examples).find(prints)
            && !program.standard_library
        {
            bail!("{}: printing needs `Import Standard Library`", e.place);
        }
        Ok(program)
    }

    fn add_file(&mut self, path: &Path) -> Result<()> {
        let id = path.canonicalize().with_context(|| format!("cannot open {}", path.display()))?;
        if self.files.contains(&id) { return Ok(()); }
        self.files.push(id);
        let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        for used in self.parse(&name, &text)? {
            self.add_file(&path.with_file_name(&used)).with_context(|| format!("{name} uses {used}"))?;
        }
        Ok(())
    }

    /// Adds one file and returns the names of the files it uses.
    fn parse(&mut self, name: &str, text: &str) -> Result<Vec<String>> {
        let mut used = vec![];
        let first = self.functions.len();
        let mut open = false; // are we inside a function?
        writeln!(self.listing, "File {name}:")?;
        let mut screen: Option<Vec<&str>> = None; // the lines below `prints`
        for (i, line) in text.lines().enumerate() {
            if let Some(lines) = &mut screen {
                if line.trim().is_empty() || line.starts_with([' ', '\t']) {
                    // Taken literally, so `//` is not a comment here.
                    writeln!(self.listing, "{:>4} | {line}", i + 1)?;
                    lines.push(line);
                    continue;
                }
                self.finish_screen(screen.take().unwrap_or_default())?;
            }
            let line = without_comment(line);
            writeln!(self.listing, "{:>4} | {line}", i + 1)?;
            let place = format!("{name}:{}", i + 1);
            let trimmed = line.trim();
            let sentence = trimmed.trim_end_matches('.');
            if trimmed.is_empty() { continue; }
            if trimmed == "---" {
                open = false;
            } else if line.starts_with([' ', '\t']) {
                if !open { bail!("{place}: this line is indented, but it doesn't belong to any function"); }
            } else if let Some(example) = trimmed.strip_prefix("Example:") {
                let function = self.functions[first..].last_mut().filter(|_| open)
                    .with_context(|| format!("{place}: this example doesn't belong to any function"))?;
                let example = parse_example(&place, example)?;
                if example.expected == Expected::Prints(String::new()) { screen = Some(vec![]); }
                if let Some(other) = function.examples.first()
                    && !same_shape(other, &example)
                {
                    bail!("{place}: this example has another form or other types than the one in {}", other.place);
                }
                function.examples.push(example);
            } else if sentence.eq_ignore_ascii_case("import standard library") {
                self.standard_library = true;
            } else if trimmed.starts_with("Import ") {
                bail!("{place}: unknown library, there is only the Standard Library");
            } else if let Some(files) = sentence.strip_prefix("Use files ").or(sentence.strip_prefix("Use file ")) {
                used.extend(files.split(',').map(|f| f.trim().to_string()).filter(|f| !f.is_empty()));
            } else {
                let words: Vec<String> = trimmed.split_whitespace()
                    .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
                let is_main = words.windows(2).any(|w| (w[0] == "called" || w[0] == "named") && w[1] == "main");
                self.functions.push(Function { place, is_main, examples: vec![] });
                open = true;
            }
        }
        if let Some(lines) = screen { self.finish_screen(lines)?; }
        self.listing.push('\n');
        Ok(used)
    }

    fn finish_screen(&mut self, lines: Vec<&str>) -> Result<()> {
        let example = self.functions.last_mut().and_then(|f| f.examples.last_mut()).context("no example")?;
        let indent = |l: &&str| l.len() - l.trim_start().len();
        let margin = lines.iter().filter(|l| !l.trim().is_empty()).map(indent).min()
            .with_context(|| format!("{}: write what should be printed in quotes, or below, with an indent", example.place))?;
        let text: Vec<&str> = lines.iter().map(|l| l.get(margin..).unwrap_or("")).collect();
        example.expected = Expected::Prints(visible(&text.join("\n")));
        Ok(())
    }

    /// Places of the functions that nothing verifies. Main can't have examples that mean anything, so it doesn't count.
    pub fn unchecked(&self) -> impl Iterator<Item = &str> {
        self.functions.iter().filter(|f| !f.is_main && f.examples.is_empty()).map(|f| f.place.as_str())
    }

    /// Functions with examples, together with the export name the LLM has to use for them.
    pub fn tested(&self) -> impl Iterator<Item = (String, &Function)> {
        self.functions.iter().filter(|f| !f.examples.is_empty()).enumerate().map(|(i, f)| (format!("f{}", i + 1), f))
    }
}

/// Cuts off a `//` comment. It has to start the line or follow a space, so web addresses are safe,
/// and it doesn't count inside quotes.
fn without_comment(line: &str) -> &str {
    let (mut quoted, mut escaped, mut before) = (false, false, ' ');
    for (i, c) in line.char_indices() {
        if !quoted && before.is_whitespace() && line[i..].starts_with("//") { return line[..i].trim_end(); }
        if c == '"' && !escaped { quoted = !quoted; }
        escaped = quoted && c == '\\' && !escaped;
        before = c;
    }
    line
}

fn same_shape(a: &Example, b: &Example) -> bool {
    let result = match (&a.expected, &b.expected) {
        (Expected::Gives(x), Expected::Gives(y)) | (Expected::Becomes(x), Expected::Becomes(y)) => x.same_type(y),
        (Expected::Prints(_), Expected::Prints(_)) => true,
        _ => false,
    };
    result && a.args.len() == b.args.len() && a.args.iter().zip(&b.args).all(|(x, y)| x.same_type(y))
}

/// Reads values from the front of a text. Every method returns None when something else is there.
struct Reader<'a>(&'a str);

impl Reader<'_> {
    fn skip(&mut self, token: &str) -> Option<()> {
        self.0 = self.0.trim_start();
        self.0 = self.0.strip_prefix(token)?;
        Some(())
    }

    fn number(&mut self) -> Option<i64> {
        self.0 = self.0.trim_start();
        let digits = self.0.strip_prefix('-').unwrap_or(self.0);
        let end = self.0.len() - digits.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let n = self.0[..end].parse().ok()?;
        self.0 = &self.0[end..];
        Some(n)
    }

    /// Comma-separated items up to the closing bracket.
    fn items<T>(&mut self, close: &str, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let mut all = vec![];
        if self.skip(close).is_some() { return Some(all); }
        loop {
            all.push(item(self)?);
            if self.skip(close).is_some() { return Some(all); }
            self.skip(",")?;
        }
    }

    fn group(&mut self) -> Option<Vec<i64>> {
        self.skip("(")?;
        self.items(")", Self::number).filter(|g| g.len() > 1)
    }

    fn value(&mut self) -> Option<Value> {
        self.0 = self.0.trim_start();
        match self.0.chars().next()? {
            '"' => {
                let mut texts = serde_json::Deserializer::from_str(self.0).into_iter::<String>();
                let text = texts.next()?.ok()?;
                self.0 = &self.0[texts.byte_offset()..];
                Some(Value::Text(text.into_bytes()))
            }
            '(' => self.group().map(Value::Group),
            '[' => {
                self.skip("[")?;
                if !self.0.trim_start().starts_with('(') {
                    return Some(Value::List { width: 1, items: self.items("]", Self::number)? });
                }
                let groups = self.items("]", Self::group)?;
                let width = groups[0].len();
                groups.iter().all(|g| g.len() == width).then(|| Value::List { width, items: groups.concat() })
            }
            _ => self.number().map(Value::Number),
        }
    }

    fn end(&mut self) -> Option<()> {
        self.0.trim().trim_start_matches('.').is_empty().then_some(())
    }
}

fn parse_example(place: &str, text: &str) -> Result<Example> {
    let (args, expected) = read_example(text).with_context(|| format!("{place}: cannot read this example. It should look like one of these:
    Example: 4, 5 gives 9.
    Example: [3, 1, 2] becomes [1, 2, 3].
    Example: 3 prints \"***\".
Values can be whole numbers, \"texts\", positions such as (2, 1), and lists of numbers or positions"))?;
    if let Expected::Becomes(result) = &expected {
        let first = args.first().filter(|a| a.same_type(result) && matches!(a, Value::List { .. } | Value::Text(_)));
        let Some(first) = first else {
            bail!("{place}: only a text or a list can be edited in place, and it has to be the first argument");
        };
        if first.count() != result.count() { bail!("{place}: editing in place can't change the length"); }
    }
    Ok(Example { place: place.into(), args, expected })
}

/// An empty `Prints` means that the text is in the lines below.
fn read_example(text: &str) -> Option<(Vec<Value>, Expected)> {
    let mut r = Reader(text);
    let mut args = vec![];
    loop {
        if r.skip("gives ").is_some() {
            let value = r.value()?;
            return r.end().map(|_| (args, Expected::Gives(value)));
        }
        if r.skip("becomes ").is_some() {
            let value = r.value()?;
            return r.end().map(|_| (args, Expected::Becomes(value)));
        }
        if r.skip("prints").is_some() {
            if matches!(r.0.trim(), "" | ":") { return Some((args, Expected::Prints(String::new()))); }
            let Value::Text(t) = r.value()? else { return None };
            let text = visible(std::str::from_utf8(&t).ok()?);
            return r.end().filter(|_| !text.is_empty()).map(|_| (args, Expected::Prints(text)));
        }
        if !args.is_empty() { r.skip(",")?; }
        args.push(r.value()?);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<(Program, Vec<String>)> {
        let mut p = Program::default();
        let used = p.parse("t.xi", text)?;
        Ok((p, used))
    }

    #[test]
    fn reads_the_skeleton() {
        let (p, used) = parse("Import Standard Library\n---\nUse files 1.xi, 2.xi\n---\nCreate a function that adds X and Y.\n    Do it.\n\nExample: 4, 5 gives 9.\n\nCreate a function called main that takes no arguments.\n    Print it.\n---\n").unwrap();
        assert!(p.standard_library);
        assert_eq!(used, ["1.xi", "2.xi"]);
        assert_eq!(p.functions.iter().map(|f| f.is_main).collect::<Vec<_>>(), [false, true]);
        assert_eq!(p.functions[0].examples[0].args, [Value::Number(4), Value::Number(5)]);
        assert_eq!(p.tested().map(|(n, f)| (n, f.place.clone())).collect::<Vec<_>>(), [("f1".into(), "t.xi:5".into())]);
    }

    #[test]
    fn finds_unchecked_functions() {
        let (p, _) = parse("Create A.\n    Do it.\nCreate B.\nExample: 1 gives 2.\nCreate a function called main.\n    Do it.").unwrap();
        assert_eq!(p.unchecked().collect::<Vec<_>>(), ["t.xi:1"]);
    }

    #[test]
    fn cuts_comments() {
        for (line, want) in [
            ("Use files 1.xi, 2.xi // just example files.", "Use files 1.xi, 2.xi"),
            ("// nothing", ""),
            ("Print \"a // b\". // c", "Print \"a // b\"."),
            (r#"Print "a \" // b"."#, r#"Print "a \" // b"."#),
            ("Print https://example.com", "Print https://example.com"),
        ] {
            assert_eq!(without_comment(line), want);
        }
    }

    #[test]
    fn reads_examples() {
        assert!(parse_example("", r#" "ok" gives 1 ."#).is_ok(), "spaces before the final dot are harmless");
        let e = parse_example("", r#" "he gives up", [] gives "ok."."#).unwrap();
        assert_eq!(e.args, [Value::Text(b"he gives up".to_vec()), Value::List { width: 1, items: vec![] }]);
        assert_eq!(e.expected, Expected::Gives(Value::Text(b"ok.".to_vec())));
        let e = parse_example("", "[2, 1] becomes [1, 2].").unwrap();
        assert_eq!(e.expected, Expected::Becomes(Value::List { width: 1, items: vec![1, 2] }));
        assert_eq!(parse_example("", "gives 3.").unwrap().args, []);
        let e = parse_example("", "[(2, 1), (1, 1)], (3, 0), [] gives (-1, 0).").unwrap();
        assert_eq!(e.args[0], Value::List { width: 2, items: vec![2, 1, 1, 1] });
        assert_eq!(e.args[0].to_string(), "[(2, 1), (1, 1)]");
        assert_eq!(e.args[1], Value::Group(vec![3, 0]));
        assert_eq!(e.expected, Expected::Gives(Value::Group(vec![-1, 0])));
        for bad in ["1 2 gives 3.", "1, gives 3.", "(1) gives 3.", "[(1, 2), (1, 2, 3)] gives 3.", "[1, (1, 2)] gives 3.", "1 gives 2 3.", "1", "\"a gives 1.", "1 prints 2."] {
            assert!(parse_example("", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn reads_what_should_be_printed() {
        let (p, _) = parse("Create F.\nExample: 2 prints \"**\".\nExample: 3 prints\n      //\n    ..*\n\n    end\n\nCreate G.\n    Do it.\n").unwrap();
        let printed: Vec<_> = p.functions[0].examples.iter().map(|e| e.expected.clone()).collect();
        assert_eq!(printed, [Expected::Prints("**".into()), Expected::Prints("  //\n..*\n\nend".into())]);
        assert_eq!(p.functions.len(), 2);
        assert!(p.listing.contains("   4 |       //\n"));
    }

    #[test]
    fn reports_mistakes_with_their_place() {
        for (text, want) in [
            ("    Print it.", "t.xi:1: this line is indented"),
            ("Example: 1 gives 2.", "t.xi:1: this example doesn't belong"),
            ("Import Windows", "t.xi:1: unknown library"),
            ("Create F.\nExample: 1 gives 2.\nExample: \"a\" gives 2.", "t.xi:3: this example has another form"),
            ("Create F.\nExample: 1.5 gives 2.", "t.xi:2: cannot read this example"),
            ("Create F.\nExample: 1 becomes 2.", "t.xi:2: only a text or a list"),
            ("Create F.\nExample: [1] becomes [1, 2].", "t.xi:2: editing in place can't"),
            ("Create F.\nExample: 1 prints\nCreate G.", "t.xi:2: write what should be printed"),
        ] {
            let e = parse(text).unwrap_err().to_string();
            assert!(e.starts_with(want), "{e}");
        }
    }
}
