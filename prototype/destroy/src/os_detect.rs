#[derive(Debug, Clone, Copy)]
pub enum OperatingSystem { Windows, Linux, MacOs, Unknown }

pub fn detect_os() -> OperatingSystem {
    if cfg!(target_os = "windows") { OperatingSystem::Windows }
    else if cfg!(target_os = "linux") { OperatingSystem::Linux }
    else if cfg!(target_os = "macos") { OperatingSystem::MacOs }
    else { OperatingSystem::Unknown }
}
