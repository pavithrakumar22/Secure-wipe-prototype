mod os_detect;
use os_detect::detect_os;
use std::{env, fs::{self, File}, io::Write, path::{Path, PathBuf}};
use walkdir::WalkDir;
use rand::{rngs::StdRng, Rng, SeedableRng, distributions::Alphanumeric};

const PASSES: usize = 3;

fn make_writable(p: &Path) {
    if let Ok(meta) = fs::metadata(p) { let mut perms = meta.permissions(); if perms.readonly() { let _ = perms.set_readonly(false); let _ = fs::set_permissions(p, perms); } }
}

fn overwrite_multi(p: &Path) -> std::io::Result<()> {
    if !p.is_file() { return Ok(()); }
    make_writable(p);
    let size = fs::metadata(p)?.len();
    let mut rng = StdRng::from_entropy();
    for pass in 0..PASSES {
        let mut f = File::options().write(true).open(p)?;
        const CHUNK: usize = 8192; let mut remaining = size; let mut buf = vec![0u8; CHUNK];
        while remaining > 0 {
            let to_write = remaining.min(CHUNK as u64) as usize;
            match pass { 0 => rng.fill(&mut buf[..to_write]), 1 => buf[..to_write].fill(0x00), _ => buf[..to_write].fill(0xAA) }
            f.write_all(&buf[..to_write])?;
            remaining -= to_write as u64;
        }
        f.flush()?; f.sync_all()?;
    }
    Ok(())
}

fn random_rename(p: &Path) -> PathBuf {
    if !p.is_file() { return p.to_path_buf(); }
    let len = p.file_name().and_then(|n| n.to_str()).map(|s| s.len()).unwrap_or(12);
    let new_name: String = StdRng::from_entropy().sample_iter(&Alphanumeric).take(len).map(char::from).collect();
    let new_path = p.with_file_name(new_name);
    match fs::rename(p, &new_path) { Ok(_) => new_path, Err(_) => p.to_path_buf() }
}

fn main() {
    let os = detect_os();
    let arg = env::args().nth(1).expect("Usage: destroy-lite <folder_path>");
    let target = Path::new(&arg);
    println!("DESTROY-LITE start | OS: {:?} | Target: {}", os, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }

    // Multi-pass overwrite then rename files
    let mut files = Vec::new();
    for entry in WalkDir::new(target).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path().to_path_buf();
        if p.is_file() { files.push(p); }
    }
    for file in files {
        if let Err(e) = overwrite_multi(&file) { eprintln!("Overwrite failed {}: {e}", file.display()); }
        let _ = random_rename(&file);
    }

    // Move the entire directory to Recycle Bin for demo restore
    match trash::delete(target) {
        Ok(_) => println!("DESTROY-LITE moved to Recycle Bin (contents overwritten & renamed)"),
        Err(e) => eprintln!("Failed to move to Recycle Bin: {e}"),
    }
}
