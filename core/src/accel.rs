use crate::config::Arch;
use crate::json::escape_json;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acceleration {
    /// Linux Kernel-based Virtual Machine (/dev/kvm)
    Kvm,
    /// macOS Hypervisor.framework / Apple Virtualization
    Hvf,
    /// Windows Hypervisor Platform
    Whpx,
    /// QEMU Tiny Code Generator with JIT (Desktop + iOS AltJIT/TrollStore + Android)
    TcgJit,
    /// QEMU Tiny Code Generator interpreter / restricted TB mode (iOS/iPadOS without JIT)
    TcgInterpreter,
}

impl Acceleration {
    pub fn as_str(&self) -> &'static str {
        match self {
            Acceleration::Kvm => "kvm",
            Acceleration::Hvf => "hvf",
            Acceleration::Whpx => "whpx",
            Acceleration::TcgJit => "tcg",
            Acceleration::TcgInterpreter => "tcg-interp",
        }
    }

    pub fn qemu_flag(&self) -> &'static str {
        match self {
            Acceleration::Kvm => "kvm",
            Acceleration::Hvf => "hvf",
            Acceleration::Whpx => "whpx",
            Acceleration::TcgJit => "tcg,thread=multi",
            Acceleration::TcgInterpreter => "tcg,thread=single,tb-size=64",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HostCapabilities {
    pub os: String,
    pub arch: Arch,
    pub cpu_cores: usize,
    pub total_memory_mb: u64,
    pub free_disk_gb: u64,
    pub hardware_accel: Option<Acceleration>,
    pub qemu_x86_64: bool,
    pub qemu_aarch64: bool,
    pub qemu_img: bool,
}

impl HostCapabilities {
    pub fn detect() -> Self {
        let os = std::env::consts::OS.to_string();
        let arch = match std::env::consts::ARCH {
            "aarch64" => Arch::Aarch64,
            "arm" => Arch::Arm,
            "riscv64" => Arch::Riscv64,
            _ => Arch::X86_64,
        };
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2);
        let total_memory_mb = detect_total_memory_mb(&os);
        let free_disk_gb = detect_free_disk_gb(&os);

        let hardware_accel = detect_hardware_accel(&os);

        Self {
            os,
            arch,
            cpu_cores,
            total_memory_mb,
            free_disk_gb,
            hardware_accel,
            qemu_x86_64: binary_exists("qemu-system-x86_64"),
            qemu_aarch64: binary_exists("qemu-system-aarch64"),
            qemu_img: binary_exists("qemu-img"),
        }
    }

    /// Selects the optimal acceleration for running a guest architecture on this host.
    pub fn best_accel_for(&self, guest_arch: Arch, allow_jit: bool) -> Acceleration {
        if guest_arch == self.arch {
            if let Some(hw) = self.hardware_accel {
                return hw;
            }
        }
        if allow_jit {
            Acceleration::TcgJit
        } else {
            Acceleration::TcgInterpreter
        }
    }

    pub fn to_json(&self) -> String {
        let hw = match self.hardware_accel {
            Some(a) => escape_json(a.as_str()),
            None => "null".to_string(),
        };
        format!(
            "{{\"os\":{},\"arch\":{},\"cpu_cores\":{},\"total_memory_mb\":{},\"free_disk_gb\":{},\"hardware_accel\":{},\"qemu_x86_64\":{},\"qemu_aarch64\":{},\"qemu_img\":{}}}",
            escape_json(&self.os),
            escape_json(self.arch.as_str()),
            self.cpu_cores,
            self.total_memory_mb,
            self.free_disk_gb,
            hw,
            self.qemu_x86_64,
            self.qemu_aarch64,
            self.qemu_img
        )
    }
}

fn detect_total_memory_mb(os: &str) -> u64 {
    match os {
        "linux" | "android" => {
            if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
                for line in content.lines() {
                    if let Some(rest) = line.strip_prefix("MemTotal:") {
                        if let Some(kb_str) = rest.split_whitespace().next() {
                            if let Ok(kb) = kb_str.parse::<u64>() {
                                return (kb / 1024).max(512);
                            }
                        }
                    }
                }
            }
            4096
        }
        "macos" => Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| (b / (1024 * 1024)).max(1024))
            .unwrap_or(8192),
        "windows" => Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| (b / (1024 * 1024)).max(1024))
            .unwrap_or(8192),
        "ios" => 4096,
        _ => 4096,
    }
}

fn detect_free_disk_gb(os: &str) -> u64 {
    if os == "windows" {
        return Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-PSDrive -Name C).Free",
            ])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| b / (1024 * 1024 * 1024))
            .unwrap_or(64);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
    Command::new("df")
        .args(["-Pk", &home])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| {
            s.lines()
                .nth(1)
                .and_then(|l| l.split_whitespace().nth(3))
                .and_then(|kb| kb.parse::<u64>().ok())
        })
        .map(|kb| kb / (1024 * 1024))
        .unwrap_or(64)
}

fn detect_hardware_accel(os: &str) -> Option<Acceleration> {
    match os {
        "linux" | "android" => {
            if Path::new("/dev/kvm").exists() {
                Some(Acceleration::Kvm)
            } else {
                None
            }
        }
        "macos" => Some(Acceleration::Hvf),
        "windows" => Some(Acceleration::Whpx),
        "ios" => None,
        _ => None,
    }
}

fn binary_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
