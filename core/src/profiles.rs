use crate::config::{Arch, DisplayBackend, GuestOs, NetworkMode, VmConfig};
use crate::json::escape_json;

#[derive(Debug, Clone)]
pub struct GuestProfile {
    pub id: &'static str,
    pub label: &'static str,
    pub guest_os: GuestOs,
    pub arch: Arch,
    pub default_cores: u32,
    pub default_memory_mb: u32,
    pub default_disk_gb: u32,
    pub uefi: bool,
    pub tpm: bool,
    pub notes: &'static str,
}

impl GuestProfile {
    pub fn to_vm_config(&self, name: &str, disk_path: String, iso_path: String) -> VmConfig {
        VmConfig {
            id: VmConfig::sanitize_id(name),
            name: name.to_string(),
            guest_os: self.guest_os,
            arch: self.arch,
            cpu_cores: self.default_cores,
            memory_mb: self.default_memory_mb,
            disk_path,
            disk_size_gb: self.default_disk_gb,
            iso_path,
            uefi: self.uefi,
            tpm: self.tpm,
            allow_jit: true,
            network: NetworkMode::UserNat,
            display: DisplayBackend::Auto,
            vnc_port: 5901,
            ssh_forward_port: 2222,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"label\":{},\"guest_os\":{},\"arch\":{},\"default_cores\":{},\"default_memory_mb\":{},\"default_disk_gb\":{},\"uefi\":{},\"tpm\":{},\"notes\":{}}}",
            escape_json(self.id),
            escape_json(self.label),
            escape_json(self.guest_os.as_str()),
            escape_json(self.arch.as_str()),
            self.default_cores,
            self.default_memory_mb,
            self.default_disk_gb,
            self.uefi,
            self.tpm,
            escape_json(self.notes)
        )
    }
}

pub fn builtin_profiles() -> Vec<GuestProfile> {
    vec![
        GuestProfile {
            id: "linux-x86_64",
            label: "Linux (x86_64)",
            guest_os: GuestOs::Linux,
            arch: Arch::X86_64,
            default_cores: 2,
            default_memory_mb: 2048,
            default_disk_gb: 32,
            uefi: true,
            tpm: false,
            notes: "Q35 + VirtIO disk/net/gpu. Supports Ubuntu, Debian, Arch, Fedora, Alpine.",
        },
        GuestProfile {
            id: "linux-aarch64",
            label: "Linux (ARM64)",
            guest_os: GuestOs::Linux,
            arch: Arch::Aarch64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 32,
            uefi: true,
            tpm: false,
            notes: "ARM64 virt machine + VirtIO. Native speed on Apple Silicon, iPadOS, and Android ARM64.",
        },
        GuestProfile {
            id: "windows-x86_64",
            label: "Windows 11 (x86_64)",
            guest_os: GuestOs::Windows,
            arch: Arch::X86_64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 64,
            uefi: true,
            tpm: true,
            notes: "Q35 + Hyper-V enlightenments + UEFI + TPM 2.0 (swtpm). Works with Windows 10/11 ISO.",
        },
        GuestProfile {
            id: "windows-aarch64",
            label: "Windows 11 (ARM64)",
            guest_os: GuestOs::Windows,
            arch: Arch::Aarch64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 64,
            uefi: true,
            tpm: true,
            notes: "ARM64 virt + UEFI + VirtIO-GPU. Ideal for Apple Silicon and ARM64 hosts.",
        },
        GuestProfile {
            id: "macos-x86_64",
            label: "macOS (x86_64 / OpenCore)",
            guest_os: GuestOs::MacOs,
            arch: Arch::X86_64,
            default_cores: 4,
            default_memory_mb: 8192,
            default_disk_gb: 80,
            uefi: true,
            tpm: false,
            notes: "Q35 + AppleSMC + ICH9 AHCI + VMXNET3/E1000. Requires OpenCore image & macOS recovery.",
        },
        GuestProfile {
            id: "macos-aarch64",
            label: "macOS (Apple Silicon / Virtualization)",
            guest_os: GuestOs::MacOs,
            arch: Arch::Aarch64,
            default_cores: 4,
            default_memory_mb: 8192,
            default_disk_gb: 80,
            uefi: true,
            tpm: false,
            notes: "Uses Apple Virtualization.framework on macOS ARM64 hosts or QEMU ARM64 virt profile.",
        },
        GuestProfile {
            id: "android-x86_64",
            label: "Android (x86_64 / BlissOS)",
            guest_os: GuestOs::Android,
            arch: Arch::X86_64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 32,
            uefi: true,
            tpm: false,
            notes: "Q35 + VirtIO-GPU + USB tablet pointer. Compatible with Android-x86 and BlissOS ISOs.",
        },
        GuestProfile {
            id: "android-aarch64",
            label: "Android (ARM64 / AOSP)",
            guest_os: GuestOs::Android,
            arch: Arch::Aarch64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 32,
            uefi: true,
            tpm: false,
            notes: "ARM64 virt + VirtIO-GPU + VirtIO-Input for AOSP / LineageOS GSI images.",
        },
        GuestProfile {
            id: "ios-arm64",
            label: "iOS / iPadOS (ARM64 Dev Target)",
            guest_os: GuestOs::IosArm64,
            arch: Arch::Aarch64,
            default_cores: 4,
            default_memory_mb: 4096,
            default_disk_gb: 32,
            uefi: true,
            tpm: false,
            notes: "ARM64 virt/vmapple-compatible QEMU profile for open-source Darwin/XNU & research kernels.",
        },
    ]
}

pub fn profiles_to_json() -> String {
    let items: Vec<String> = builtin_profiles().iter().map(|p| p.to_json()).collect();
    format!("[{}]", items.join(","))
}
