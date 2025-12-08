mod os_detect;
use os_detect::detect_os;
use std::{env, path::Path};

fn main() {
    let os = detect_os();
    let arg = env::args().nth(1).expect("Usage: clean-lite <folder_path>");
    let target = Path::new(&arg);
    println!("CLEAN-LITE start | OS: {:?} | Target: {}", os, target.display());
    if !target.exists() { eprintln!("Target does not exist"); return; }
    match trash::delete(target) {
        Ok(_) => println!("CLEAN-LITE moved to Recycle Bin"),
        Err(e) => eprintln!("Failed to move to Recycle Bin: {e}"),
    }
}
