mod os_detect;
use os_detect::detect_os;
use std::{env, fs::{self, File}, io::{Write}, path::Path};
use walkdir::WalkDir; use rand::{Rng, rngs::StdRng, SeedableRng};

fn overwrite_once(p: &Path) -> std::io::Result<()> {
    if !p.is_file() { return Ok(()); }
    let metadata = fs::metadata(p)?; let size = metadata.len();
    let mut f = File::options().write(true).open(p)?;
    let mut rng = StdRng::from_entropy();
    const CHUNK: usize = 8192; let mut remaining = size;
    let mut buf = vec![0u8; CHUNK];
    while remaining > 0 { let to_write = remaining.min(CHUNK as u64) as usize; rng.fill(&mut buf[..to_write]); f.write_all(&buf[..to_write])?; remaining -= to_write as u64; }
    f.flush()?; Ok(())
}

fn purge_dir(root: &Path) {
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            if let Err(e) = overwrite_once(p) { eprintln!("Failed overwrite {}: {e}", p.display()); }
            if let Err(e) = fs::remove_file(p) { eprintln!("Failed delete {}: {e}", p.display()); }
        }
    }
    // remove directories bottom-up
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()).collect::<Vec<_>>().into_iter().rev() {
        let p = entry.path();
        if p.is_dir() {
            if let Err(e) = fs::remove_dir(p) { /* may fail if not empty yet */ }
        }
    }
    // finally remove root if still exists
    if let Err(e) = fs::remove_dir(root) { eprintln!("Final dir removal failed: {e}"); }
}

fn main() {
    let os = detect_os();
    let arg = env::args().nth(1).expect("Usage: purge <folder_path>");
    let target = Path::new(&arg);
    println!("PURGE start | OS: {:?} | Target: {}", os, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }
    purge_dir(target);
    println!("PURGE completed");
}
