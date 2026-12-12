//! Standard input, as whole lines or as single keys. The terminal is switched to the mode the
//! program needs and always restored: at the end, after a crash, and when a signal stops it.
use std::io::{Error, ErrorKind, Result};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub const NO_KEY: i32 = 0;
pub const END: i32 = -1;
pub const UP: i32 = -2;
pub const DOWN: i32 = -3;
pub const RIGHT: i32 = -4;
pub const LEFT: i32 = -5;

/// How long the rest of an escape sequence may take. A lone Escape key is one that nothing follows.
const SEQUENCE: Duration = Duration::from_millis(25);

/// The settings from before the first key was read. None if the input is not a terminal.
static ORIGINAL: OnceLock<Option<libc::termios>> = OnceLock::new();

#[derive(Default)]
pub struct Input {
    key_mode: bool,
    /// Bytes that have arrived but were not used yet.
    pending: Vec<u8>,
}

impl Input {
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        if std::mem::take(&mut self.key_mode) { restore(); }
        if self.pending.is_empty() { return read_input(buffer); }
        let n = buffer.len().min(self.pending.len());
        buffer[..n].copy_from_slice(&self.pending[..n]);
        self.pending.drain(..n);
        Ok(n)
    }

    /// Waits for a key for this many milliseconds, or forever if the number is negative.
    pub fn key(&mut self, milliseconds: i64) -> Result<i32> {
        if !std::mem::replace(&mut self.key_mode, true) { enter_key_mode(); }
        let deadline = u64::try_from(milliseconds).ok().and_then(|ms| Instant::now().checked_add(Duration::from_millis(ms)));
        let mut complete = false; // the sequence that has begun will not continue
        loop {
            match decode(&self.pending, complete) {
                Decoded::Key(key, used) => {
                    self.pending.drain(..used);
                    complete = false;
                    if key != NO_KEY { return Ok(key); }
                }
                Decoded::Nothing => match self.more(deadline)? {
                    Some(0) => return Ok(END),
                    Some(_) => {}
                    None => return Ok(NO_KEY),
                },
                Decoded::Incomplete => complete = matches!(self.more(Some(Instant::now() + SEQUENCE))?, None | Some(0)),
            }
        }
    }

    /// Reads whatever arrives before the deadline. Some(0) is the end of the input.
    fn more(&mut self, deadline: Option<Instant>) -> Result<Option<usize>> {
        if !wait(deadline)? { return Ok(None); }
        let mut buffer = [0; 64];
        let n = read_input(&mut buffer)?;
        self.pending.extend_from_slice(&buffer[..n]);
        Ok(Some(n))
    }
}

#[derive(Debug, PartialEq)]
enum Decoded {
    /// A key and the number of bytes it took. NO_KEY stands for bytes to skip.
    Key(i32, usize),
    Incomplete,
    Nothing,
}

/// With `complete`, nothing more is coming, so an unfinished sequence has to be read as it is.
fn decode(bytes: &[u8], complete: bool) -> Decoded {
    let Some(&first) = bytes.first() else { return Decoded::Nothing };
    if first == 0x1b {
        let rest = &bytes[1..];
        return match rest.first() {
            None if complete => Decoded::Key(0x1b, 1),
            None => Decoded::Incomplete,
            Some(b'[' | b'O') => match rest[1..].iter().position(|b| (0x40..=0x7e).contains(b)) {
                Some(end) => {
                    let key = match rest[1 + end] { b'A' => UP, b'B' => DOWN, b'C' => RIGHT, b'D' => LEFT, _ => NO_KEY };
                    Decoded::Key(key, end + 3)
                }
                None if complete => Decoded::Key(NO_KEY, bytes.len()),
                None => Decoded::Incomplete,
            },
            Some(_) => Decoded::Key(0x1b, 1),
        };
    }
    let length = match first { 0xc0..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf7 => 4, _ => 1 };
    if bytes.len() < length && !complete { return Decoded::Incomplete; }
    match bytes.get(..length).and_then(|b| std::str::from_utf8(b).ok()).and_then(|s| s.chars().next()) {
        Some(c) => Decoded::Key(c as i32, length),
        None => Decoded::Key(NO_KEY, 1),
    }
}

/// Puts the terminal back the way it was and shows the cursor. Does nothing if no key was ever read.
/// It is also called from a signal handler, so it may only use functions that are safe there.
pub fn restore() {
    if let Some(Some(original)) = ORIGINAL.get() {
        const SHOW_CURSOR: &[u8] = b"\x1b[?25h";
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, original);
            if libc::isatty(1) == 1 { libc::write(1, SHOW_CURSOR.as_ptr().cast(), SHOW_CURSOR.len()); }
        }
    }
}

extern "C" fn stopped(signal: libc::c_int) {
    restore();
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

fn enter_key_mode() {
    let original = ORIGINAL.get_or_init(|| unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        (libc::tcgetattr(0, &mut t) == 0).then_some(t)
    });
    let Some(mut keys) = *original else { return };
    keys.c_lflag &= !(libc::ICANON | libc::ECHO);
    keys.c_cc[libc::VMIN] = 1;
    keys.c_cc[libc::VTIME] = 0;
    unsafe {
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT] {
            libc::signal(signal, stopped as extern "C" fn(libc::c_int) as libc::sighandler_t);
        }
        libc::tcsetattr(0, libc::TCSANOW, &keys);
    }
}

fn read_input(buffer: &mut [u8]) -> Result<usize> {
    loop {
        let n = unsafe { libc::read(0, buffer.as_mut_ptr().cast(), buffer.len()) };
        if n >= 0 { return Ok(n as usize); }
        let e = Error::last_os_error();
        if e.kind() != ErrorKind::Interrupted { return Err(e); }
    }
}

/// Returns false if nothing arrived before the deadline.
fn wait(deadline: Option<Instant>) -> Result<bool> {
    loop {
        let left = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        // Rounded up, so that it doesn't spin during the last millisecond.
        let timeout = left.map_or(-1, |l| l.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32);
        let mut fd = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        match unsafe { libc::poll(&mut fd, 1, timeout) } {
            0 if left.is_some_and(|l| l.as_millis() < i32::MAX as u128) => return Ok(false),
            n if n > 0 => return Ok(true),
            0 => {}
            _ => {
                let e = Error::last_os_error();
                if e.kind() != ErrorKind::Interrupted { return Err(e); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_keys() {
        for (bytes, complete, want) in [
            (&b""[..], false, Decoded::Nothing),
            (b"qx", false, Decoded::Key('q' as i32, 1)),
            (b"\n", false, Decoded::Key(10, 1)),
            (b"\x1b[A\x1b[B", false, Decoded::Key(UP, 3)),
            (b"\x1bOD", false, Decoded::Key(LEFT, 3)),
            (b"\x1b[1;5C", false, Decoded::Key(RIGHT, 6)),
            (b"\x1b[3~", false, Decoded::Key(NO_KEY, 4)),
            (b"\x1b", false, Decoded::Incomplete),
            (b"\x1b[", false, Decoded::Incomplete),
            (b"\x1b", true, Decoded::Key(27, 1)),
            (b"\xc5", false, Decoded::Incomplete),
            ("łx".as_bytes(), false, Decoded::Key('ł' as i32, 2)),
            (b"\xff", false, Decoded::Key(NO_KEY, 1)),
        ] {
            assert_eq!(decode(bytes, complete), want, "{bytes:?}");
        }
    }
}
