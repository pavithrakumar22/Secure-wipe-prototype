mod os_detect;
use os_detect::detect_os;
use std::{env, fs::{self, File}, io::Write, path::{Path, PathBuf}};
use walkdir::WalkDir; use rand::{Rng, rngs::StdRng, SeedableRng, distributions::Alphanumeric};

fn clamp_passes(n: usize) -> usize { n.min(7).max(3) }

fn parse_args() -> (PathBuf, usize) {
    let mut args = env::args().skip(1);
    let mut target: Option<PathBuf> = None;
    let mut passes: Option<usize> = None;
    while let Some(a) = args.next() {
        if a == "-p" || a == "--passes" { if let Some(v) = args.next() { if let Ok(n) = v.parse::<usize>() { passes = Some(n); } } continue; }
        if let Some(rest) = a.strip_prefix("--passes=") { if let Ok(n) = rest.parse::<usize>() { passes = Some(n); } continue; }
        if target.is_none() { target = Some(PathBuf::from(a)); } else { /* ignore extra */ }
    }
    let target = target.expect("Usage: destroy <folder_path> [--passes N | -p N]");
    let passes = clamp_passes(passes.unwrap_or(3));
    (target, passes)
}

fn make_writable(p: &Path) {
    if let Ok(meta) = fs::metadata(p) { let mut perms = meta.permissions(); if perms.readonly() { let _ = perms.set_readonly(false); let _ = fs::set_permissions(p, perms); } }
}

fn overwrite_multi(p: &Path, passes: usize) -> std::io::Result<()> {
    if !p.is_file() { return Ok(()); }
    make_writable(p);
    let size = fs::metadata(p)?.len();
    let mut rng = StdRng::from_entropy();
    for pass in 0..passes {
        let mut f = File::options().write(true).open(p)?;
        const CHUNK: usize = 8192; let mut remaining = size; let mut buf = vec![0u8; CHUNK];
        while remaining > 0 { let to_write = remaining.min(CHUNK as u64) as usize; match pass { 0 => rng.fill(&mut buf[..to_write]), 1 => buf[..to_write].fill(0x00), _ => buf[..to_write].fill(0xAA) }; f.write_all(&buf[..to_write])?; remaining -= to_write as u64; }
        f.flush()?; f.sync_all()?;
    }
    Ok(())
}

fn random_rename(p: &Path) -> PathBuf {
    if !p.is_file() { return p.to_path_buf(); }
    make_writable(p);
    let len = p.file_name().and_then(|n| n.to_str()).map(|s| s.len()).unwrap_or(12);
    let new_name: String = StdRng::from_entropy().sample_iter(&Alphanumeric).take(len).map(char::from).collect();
    let new_path = p.with_file_name(new_name);
    match fs::rename(p, &new_path) { Ok(_) => new_path, Err(e) => { eprintln!("Rename failed {}: {e}", p.display()); p.to_path_buf() } }
}

fn destroy_dir(root: &Path, passes: usize) {
    let mut files = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) { let p = entry.path().to_path_buf(); if p.is_file() { files.push(p); } }
    for file in files { if let Err(e) = overwrite_multi(&file, passes) { eprintln!("Overwrite failed {}: {e}", file.display()); } let renamed = random_rename(&file); if renamed.exists() { let _ = fs::remove_file(&renamed); } }
    // Attempt metadata disturbance: create and delete dummy files
    for i in 0..5 { let dummy = root.join(format!(".__meta_dummy_{i}")); if let Ok(mut f) = File::create(&dummy) { let _ = f.write_all(b"X"); let _ = f.sync_all(); } let _ = fs::remove_file(&dummy); }
    // remove directories bottom-up
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()).collect::<Vec<_>>().into_iter().rev() { let p = entry.path(); if p.is_dir() { let _ = fs::remove_dir(p); } }
    let _ = fs::remove_dir(root);
}

fn main() {
    let os = detect_os();
    let (target, passes) = parse_args();
    println!("DESTROY start | OS: {:?} | Passes: {} | Target: {}", os, passes, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }
    destroy_dir(&target, passes);
    println!("DESTROY completed");
}
