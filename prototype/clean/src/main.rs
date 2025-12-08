mod os_detect;
use os_detect::detect_os;
use std::env; use std::path::Path; use std::fs;

fn main() {
    let os = detect_os();
    let arg = env::args().nth(1).expect("Usage: clean <folder_path>");
    let target = Path::new(&arg);
    println!("CLEAN start | OS: {:?} | Target: {}", os, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }
    match fs::remove_dir_all(target) {
        Ok(_) => println!("CLEAN completed"),
        Err(e) => eprintln!("Error removing directory: {e}"),
    }
}
