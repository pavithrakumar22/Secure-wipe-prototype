mod os_detect;
use os_detect::detect_os;
use std::{env, fs::{self, File}, io::Write, path::Path};
use walkdir::WalkDir;
use rand::{rngs::StdRng, Rng, SeedableRng};

fn make_writable(p: &Path) {
    if let Ok(meta) = fs::metadata(p) {
        let mut perms = meta.permissions();
        if perms.readonly() { let _ = perms.set_readonly(false); let _ = fs::set_permissions(p, perms); }
    }
}

fn overwrite_once(p: &Path) -> std::io::Result<()> {
    if !p.is_file() { return Ok(()); }
    make_writable(p);
    let size = fs::metadata(p)?.len();
    let mut f = File::options().write(true).open(p)?;
    let mut rng = StdRng::from_entropy();
    const CHUNK: usize = 8192; let mut remaining = size; let mut buf = vec![0u8; CHUNK];
    while remaining > 0 {
        let to_write = remaining.min(CHUNK as u64) as usize;
        rng.fill(&mut buf[..to_write]);
        f.write_all(&buf[..to_write])?;
        remaining -= to_write as u64;
    }
    f.flush()?; f.sync_all()?; Ok(())
}

fn main() {
    let os = detect_os();
    let arg = env::args().nth(1).expect("Usage: purge-lite <folder_path>");
    let target = Path::new(&arg);
    println!("PURGE-LITE start | OS: {:?} | Target: {}", os, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }

    // Overwrite all files once with random data
    for entry in WalkDir::new(target).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            if let Err(e) = overwrite_once(p) { eprintln!("Overwrite failed {}: {e}", p.display()); }
        }
    }

    // Move the entire directory to Recycle Bin so it can be restored for demo
    match trash::delete(target) {
        Ok(_) => println!("PURGE-LITE moved to Recycle Bin (contents overwritten)"),
        Err(e) => eprintln!("Failed to move to Recycle Bin: {e}"),
    }
}
