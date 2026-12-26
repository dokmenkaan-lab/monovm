use crate::json::{escape_json, parse_flat_object};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    Aarch64,
    Arm,
    Riscv64,
}

impl Arch {
    pub fn as_str(&self) -> &'static str {
        match self {
            Arch::X86_64 => "x86_64",
            Arch::Aarch64 => "aarch64",
            Arch::Arm => "arm",
            Arch::Riscv64 => "riscv64",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "x86_64" | "amd64" | "x64" => Ok(Arch::X86_64),
            "aarch64" | "arm64" => Ok(Arch::Aarch64),
            "arm" | "armv7" => Ok(Arch::Arm),
            "riscv64" => Ok(Arch::Riscv64),
            other => Err(format!("unsupported architecture: {}", other)),
        }
    }

    pub fn qemu_binary(&self) -> &'static str {
        match self {
            Arch::X86_64 => "qemu-system-x86_64",
            Arch::Aarch64 => "qemu-system-aarch64",
            Arch::Arm => "qemu-system-arm",
            Arch::Riscv64 => "qemu-system-riscv64",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestOs {
    Linux,
    Windows,
    MacOs,
    Android,
    IosArm64,
    Other,
}

impl GuestOs {
    pub fn as_str(&self) -> &'static str {
        match self {
            GuestOs::Linux => "linux",
            GuestOs::Windows => "windows",
            GuestOs::MacOs => "macos",
            GuestOs::Android => "android",
            GuestOs::IosArm64 => "ios-arm64",
            GuestOs::Other => "other",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "linux" => Ok(GuestOs::Linux),
            "windows" | "win11" | "win10" => Ok(GuestOs::Windows),
            "macos" | "darwin" | "osx" => Ok(GuestOs::MacOs),
            "android" => Ok(GuestOs::Android),
            "ios" | "ipados" | "ios-arm64" => Ok(GuestOs::IosArm64),
            "other" => Ok(GuestOs::Other),
            other => Err(format!("unsupported guest os: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkMode {
    UserNat,
    Isolated,
    None,
}

impl NetworkMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            NetworkMode::UserNat => "user-nat",
            NetworkMode::Isolated => "isolated",
            NetworkMode::None => "none",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "isolated" => NetworkMode::Isolated,
            "none" => NetworkMode::None,
            _ => NetworkMode::UserNat,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayBackend {
    Auto,
    Vnc,
    Spice,
    Headless,
}

impl DisplayBackend {
    pub fn as_str(&self) -> &'static str {
        match self {
            DisplayBackend::Auto => "auto",
            DisplayBackend::Vnc => "vnc",
            DisplayBackend::Spice => "spice",
            DisplayBackend::Headless => "headless",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "vnc" => DisplayBackend::Vnc,
            "spice" => DisplayBackend::Spice,
            "headless" | "none" => DisplayBackend::Headless,
            _ => DisplayBackend::Auto,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VmConfig {
    pub id: String,
    pub name: String,
    pub guest_os: GuestOs,
    pub arch: Arch,
    pub cpu_cores: u32,
    pub memory_mb: u32,
    pub disk_path: String,
    pub disk_size_gb: u32,
    pub iso_path: String,
    pub uefi: bool,
    pub tpm: bool,
    pub allow_jit: bool,
    pub network: NetworkMode,
    pub display: DisplayBackend,
    pub vnc_port: u16,
    pub ssh_forward_port: u16,
}

impl VmConfig {
    pub fn sanitize_id(name: &str) -> String {
        let mut id = String::new();
        for ch in name.chars() {
            if ch.is_ascii_alphanumeric() {
                id.push(ch.to_ascii_lowercase());
            } else if ch == ' ' || ch == '-' || ch == '_' {
                if !id.ends_with('-') && !id.is_empty() {
                    id.push('-');
                }
            }
        }
        let trimmed = id.trim_matches('-').to_string();
        if trimmed.is_empty() {
            "vm-default".to_string()
        } else {
            trimmed
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"name\":{},\"guest_os\":{},\"arch\":{},\"cpu_cores\":{},\"memory_mb\":{},\"disk_path\":{},\"disk_size_gb\":{},\"iso_path\":{},\"uefi\":{},\"tpm\":{},\"allow_jit\":{},\"network\":{},\"display\":{},\"vnc_port\":{},\"ssh_forward_port\":{}}}",
            escape_json(&self.id),
            escape_json(&self.name),
            escape_json(self.guest_os.as_str()),
            escape_json(self.arch.as_str()),
            self.cpu_cores,
            self.memory_mb,
            escape_json(&self.disk_path),
            self.disk_size_gb,
            escape_json(&self.iso_path),
            self.uefi,
            self.tpm,
            self.allow_jit,
            escape_json(self.network.as_str()),
            escape_json(self.display.as_str()),
            self.vnc_port,
            self.ssh_forward_port,
        )
    }

    pub fn from_json(input: &str) -> Result<Self, String> {
        let map = parse_flat_object(input)?;
        let name = map
            .get("name")
            .cloned()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "missing field 'name'".to_string())?;
        let id = map
            .get("id")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| Self::sanitize_id(&name));
        let guest_os = GuestOs::from_str(map.get("guest_os").map(String::as_str).unwrap_or("linux"))?;
        let arch = Arch::from_str(map.get("arch").map(String::as_str).unwrap_or("x86_64"))?;
        let cpu_cores = map
            .get("cpu_cores")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(2)
            .clamp(1, 64);
        let memory_mb = map
            .get("memory_mb")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(2048)
            .clamp(256, 262144);
        let disk_size_gb = map
            .get("disk_size_gb")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(32)
            .clamp(1, 4096);
        let disk_path = map.get("disk_path").cloned().unwrap_or_default();
        let iso_path = map.get("iso_path").cloned().unwrap_or_default();
        let uefi = map.get("uefi").map(|v| v == "true").unwrap_or(true);
        let tpm = map.get("tpm").map(|v| v == "true").unwrap_or(false);
        let allow_jit = map.get("allow_jit").map(|v| v != "false").unwrap_or(true);
        let network = NetworkMode::from_str(
            map.get("network").map(String::as_str).unwrap_or("user-nat"),
        );
        let display = DisplayBackend::from_str(
            map.get("display").map(String::as_str).unwrap_or("auto"),
        );
        let vnc_port = map
            .get("vnc_port")
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(5901);
        let ssh_forward_port = map
            .get("ssh_forward_port")
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(2222);

        Ok(Self {
            id,
            name,
            guest_os,
            arch,
            cpu_cores,
            memory_mb,
            disk_path,
            disk_size_gb,
            iso_path,
            uefi,
            tpm,
            allow_jit,
            network,
            display,
            vnc_port,
            ssh_forward_port,
        })
    }
}

pub struct VmStore {
    root: PathBuf,
}

impl VmStore {
    pub fn default_store() -> Result<Self, String> {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());
        Self::at(PathBuf::from(home).join(".monovm"))
    }

    pub fn at<P: AsRef<Path>>(root: P) -> Result<Self, String> {
        let root_buf = root.as_ref().to_path_buf();
        fs::create_dir_all(root_buf.join("vms"))
            .map_err(|e| format!("failed to create vm store: {}", e))?;
        fs::create_dir_all(root_buf.join("disks"))
            .map_err(|e| format!("failed to create disk store: {}", e))?;
        Ok(Self { root: root_buf })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn default_disk_path(&self, id: &str) -> PathBuf {
        self.root.join("disks").join(format!("{}.qcow2", id))
    }

    pub fn save(&self, vm: &VmConfig) -> Result<(), String> {
        let path = self.root.join("vms").join(format!("{}.json", vm.id));
        fs::write(&path, vm.to_json()).map_err(|e| format!("failed to save VM: {}", e))
    }

    pub fn load(&self, id: &str) -> Result<VmConfig, String> {
        let path = self.root.join("vms").join(format!("{}.json", id));
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("VM '{}' not found: {}", id, e))?;
        VmConfig::from_json(&content)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let path = self.root.join("vms").join(format!("{}.json", id));
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("failed to delete VM: {}", e))?;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<VmConfig>, String> {
        let dir = self.root.join("vms");
        let mut vms = Vec::new();
        let entries = fs::read_dir(&dir).map_err(|e| format!("failed to read vms dir: {}", e))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(vm) = VmConfig::from_json(&content) {
                        vms.push(vm);
                    }
                }
            }
        }
        vms.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(vms)
    }
}
