//! Standalone programs: a copy of the xion executable with the compiled module attached to its end.
use anyhow::{Context, Result};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

// The file ends with: module, standard library flag (1 byte), module length (8 bytes), MAGIC.
const MAGIC: &[u8; 16] = b"XION-PROGRAM-v1\0";
const FOOTER: usize = 1 + 8 + MAGIC.len();

pub struct Bundle {
    pub wasm: Vec<u8>,
    pub standard_library: bool,
}

pub fn write(out: &Path, wasm: &[u8], standard_library: bool) -> Result<()> {
    // Written next to the target and renamed, so a copy that is still running is not a problem.
    let temporary = out.with_extension("tmp");
    let xion = std::env::current_exe().context("cannot find the xion executable")?;
    let attempt = || -> Result<()> {
        std::fs::copy(&xion, &temporary)?;
        let mut file = OpenOptions::new().append(true).open(&temporary)?;
        file.write_all(wasm)?;
        file.write_all(&[standard_library as u8])?;
        file.write_all(&(wasm.len() as u64).to_le_bytes())?;
        file.write_all(MAGIC)?;
        drop(file);
        Ok(std::fs::rename(&temporary, out)?)
    };
    attempt().inspect_err(|_| { let _ = std::fs::remove_file(&temporary); })
        .with_context(|| format!("cannot write {}", out.display()))
}

/// The program attached to this executable, if there is one.
pub fn attached() -> Result<Option<Bundle>> { read(&std::env::current_exe()?) }

fn read(path: &Path) -> Result<Option<Bundle>> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    if size < FOOTER as u64 { return Ok(None); }
    file.seek(SeekFrom::End(-(FOOTER as i64)))?;
    let mut footer = [0; FOOTER];
    file.read_exact(&mut footer)?;
    if footer[9..] != MAGIC[..] { return Ok(None); }
    let length = u64::from_le_bytes(footer[1..9].try_into()?);
    let start = (size - FOOTER as u64).checked_sub(length).context("this program is damaged")?;
    file.seek(SeekFrom::Start(start))?;
    let mut wasm = vec![0; length as usize];
    file.read_exact(&mut wasm)?;
    Ok(Some(Bundle { wasm, standard_library: footer[0] == 1 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_wrote() {
        let out = std::env::temp_dir().join(format!("xion-bundle-{}", std::process::id()));
        write(&out, b"module", true).unwrap();
        let bundle = read(&out).unwrap().unwrap();
        std::fs::remove_file(&out).unwrap();
        assert_eq!((bundle.wasm.as_slice(), bundle.standard_library), (&b"module"[..], true));
        assert!(attached().unwrap().is_none());
    }
}
