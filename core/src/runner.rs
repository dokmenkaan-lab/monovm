use crate::accel::{Acceleration, HostCapabilities};
use crate::config::{Arch, DisplayBackend, GuestOs, NetworkMode, VmConfig};
use crate::json::{escape_json, json_str_array};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone)]
pub struct QemuCommand {
    pub binary: String,
    pub args: Vec<String>,
    pub accel: Acceleration,
}

impl QemuCommand {
    pub fn build(vm: &VmConfig, host: &HostCapabilities) -> Self {
        let accel = host.best_accel_for(vm.arch, vm.allow_jit);
        let binary = vm.arch.qemu_binary().to_string();
        let mut args = Vec::new();

        args.push("-name".to_string());
        args.push(vm.name.clone());

        // Machine & acceleration
        let machine = match vm.arch {
            Arch::X86_64 => format!("q35,accel={}", accel.qemu_flag()),
            Arch::Aarch64 => format!("virt,accel={}", accel.qemu_flag()),
            Arch::Arm => format!("virt,accel={}", accel.qemu_flag()),
            Arch::Riscv64 => format!("virt,accel={}", accel.qemu_flag()),
        };
        args.push("-machine".to_string());
        args.push(machine);

        // CPU model
        let cpu = match (vm.arch, accel, vm.guest_os) {
            (Arch::X86_64, Acceleration::Kvm | Acceleration::Hvf | Acceleration::Whpx, GuestOs::Windows) => {
                "host,hv_relaxed,hv_spinlocks=0x1fff,hv_vapic,hv_time"
            }
            (Arch::X86_64, Acceleration::Kvm | Acceleration::Hvf | Acceleration::Whpx, GuestOs::MacOs) => {
                "Penryn,kvm=on,vendor=GenuineIntel,+invtsc,vmware-cpuid-freq=on,+ssse3,+sse4.2,+popcnt,+avx,+aes,+xsave,+xsaveopt,check"
            }
            (Arch::X86_64, Acceleration::Kvm | Acceleration::Hvf | Acceleration::Whpx, _) => "host",
            (Arch::X86_64, _, GuestOs::MacOs) => {
                "Penryn,vendor=GenuineIntel,+ssse3,+sse4.2,+popcnt,+avx,+aes"
            }
            (Arch::X86_64, _, _) => "max",
            (Arch::Aarch64, Acceleration::Kvm | Acceleration::Hvf, _) => "host",
            (Arch::Aarch64, _, _) => "max",
            (Arch::Arm, _, _) => "cortex-a15",
            (Arch::Riscv64, _, _) => "rv64",
        };
        args.push("-cpu".to_string());
        args.push(cpu.to_string());

        // SMP & RAM
        args.push("-smp".to_string());
        args.push(format!("cpus={}", vm.cpu_cores.max(1)));
        args.push("-m".to_string());
        args.push(format!("{}M", vm.memory_mb.max(256)));

        // Guest-specific hardware quirks
        if vm.guest_os == GuestOs::MacOs && vm.arch == Arch::X86_64 {
            args.push("-device".to_string());
            args.push("isa-applesmc,osk=ourhardworkbythesewordsguardedpleasedontsteal(c)AppleComputerInc".to_string());
            args.push("-smbios".to_string());
            args.push("type=2".to_string());
        }

        // UEFI firmware hints if present on host
        if vm.uefi {
            if let Some(fw) = find_uefi_firmware(vm.arch) {
                args.push("-bios".to_string());
                args.push(fw);
            }
        }

        // Primary disk
        if !vm.disk_path.is_empty() {
            let format = if vm.disk_path.ends_with(".qcow2") {
                "qcow2"
            } else {
                "raw"
            };
            let iface = match vm.guest_os {
                GuestOs::MacOs => "ide",
                _ => "virtio",
            };
            args.push("-drive".to_string());
            args.push(format!(
                "file={},format={},if={},cache=writeback",
                vm.disk_path, format, iface
            ));
        }

        // Installer ISO
        if !vm.iso_path.is_empty() {
            args.push("-cdrom".to_string());
            args.push(vm.iso_path.clone());
            args.push("-boot".to_string());
            args.push("d".to_string());
        }

        // Networking
        match vm.network {
            NetworkMode::UserNat => {
                let netdev = if vm.ssh_forward_port > 0 {
                    format!(
                        "user,id=net0,hostfwd=tcp::{}-:22",
                        vm.ssh_forward_port
                    )
                } else {
                    "user,id=net0".to_string()
                };
                args.push("-netdev".to_string());
                args.push(netdev);
                args.push("-device".to_string());
                let nic = match vm.guest_os {
                    GuestOs::MacOs => "vmxnet3,netdev=net0",
                    _ => "virtio-net-pci,netdev=net0",
                };
                args.push(nic.to_string());
            }
            NetworkMode::Isolated => {
                args.push("-netdev".to_string());
                args.push("user,id=net0,restrict=on".to_string());
                args.push("-device".to_string());
                args.push("virtio-net-pci,netdev=net0".to_string());
            }
            NetworkMode::None => {
                args.push("-nic".to_string());
                args.push("none".to_string());
            }
        }

        // Display & GPU
        match vm.display {
            DisplayBackend::Headless => {
                args.push("-nographic".to_string());
            }
            DisplayBackend::Vnc => {
                let display_num = vm.vnc_port.saturating_sub(5900);
                args.push("-device".to_string());
                args.push("virtio-gpu-pci".to_string());
                args.push("-vnc".to_string());
                args.push(format!("127.0.0.1:{}", display_num));
            }
            DisplayBackend::Spice => {
                args.push("-device".to_string());
                args.push("virtio-gpu-pci".to_string());
                args.push("-spice".to_string());
                args.push(format!("port={},disable-ticketing=on", vm.vnc_port));
            }
            DisplayBackend::Auto => {
                args.push("-device".to_string());
                args.push(match vm.arch {
                    Arch::X86_64 => "virtio-vga".to_string(),
                    _ => "virtio-gpu-pci".to_string(),
                });
                args.push("-device".to_string());
                args.push("qemu-xhci".to_string());
                args.push("-device".to_string());
                args.push("usb-kbd".to_string());
                args.push("-device".to_string());
                args.push("usb-tablet".to_string());
            }
        }

        // RNG entropy device for fast guest boot
        args.push("-device".to_string());
        args.push("virtio-rng-pci".to_string());

        Self {
            binary,
            args,
            accel,
        }
    }

    pub fn shell_line(&self) -> String {
        let mut parts = Vec::with_capacity(self.args.len() + 1);
        parts.push(self.binary.clone());
        for a in &self.args {
            if a.contains(' ') || a.contains('(') || a.contains(')') {
                parts.push(format!("'{}'", a.replace('\'', "'\\''")));
            } else {
                parts.push(a.clone());
            }
        }
        parts.join(" ")
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"binary\":{},\"accel\":{},\"args\":{},\"shell\":{}}}",
            escape_json(&self.binary),
            escape_json(self.accel.as_str()),
            json_str_array(&self.args),
            escape_json(&self.shell_line())
        )
    }
}

fn find_uefi_firmware(arch: Arch) -> Option<String> {
    let candidates: &[&str] = match arch {
        Arch::X86_64 => &[
            "/usr/share/OVMF/OVMF_CODE.fd",
            "/usr/share/ovmf/OVMF.fd",
            "/usr/share/edk2/x64/OVMF_CODE.fd",
            "/opt/homebrew/share/qemu/edk2-x86_64-code.fd",
            "/usr/local/share/qemu/edk2-x86_64-code.fd",
        ],
        Arch::Aarch64 => &[
            "/usr/share/AAVMF/AAVMF_CODE.fd",
            "/usr/share/qemu-efi-aarch64/QEMU_EFI.fd",
            "/opt/homebrew/share/qemu/edk2-aarch64-code.fd",
            "/usr/local/share/qemu/edk2-aarch64-code.fd",
        ],
        _ => &[],
    };
    for p in candidates {
        if Path::new(p).exists() {
            return Some((*p).to_string());
        }
    }
    None
}

/// Tracks running VM child processes managed by the current monovm instance.
#[derive(Default)]
pub struct VmRuntime {
    children: BTreeMap<String, Child>,
}

impl VmRuntime {
    pub fn new() -> Self {
        Self {
            children: BTreeMap::new(),
        }
    }

    pub fn start(&mut self, vm: &VmConfig, host: &HostCapabilities) -> Result<u32, String> {
        self.reap_exited();
        if self.children.contains_key(&vm.id) {
            return Err(format!("VM '{}' is already running", vm.id));
        }

        let cmd = QemuCommand::build(vm, host);
        let child = Command::new(&cmd.binary)
            .args(&cmd.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                format!(
                    "failed to launch '{}': {} (ensure QEMU is installed)",
                    cmd.binary, e
                )
            })?;

        let pid = child.id();
        self.children.insert(vm.id.clone(), child);
        Ok(pid)
    }

    pub fn stop(&mut self, id: &str) -> Result<(), String> {
        if let Some(mut child) = self.children.remove(id) {
            let _ = child.kill();
            let _ = child.wait();
            Ok(())
        } else {
            Err(format!("VM '{}' is not running", id))
        }
    }

    pub fn is_running(&mut self, id: &str) -> bool {
        self.reap_exited();
        self.children.contains_key(id)
    }

    pub fn running_ids(&mut self) -> Vec<String> {
        self.reap_exited();
        self.children.keys().cloned().collect()
    }

    fn reap_exited(&mut self) {
        let mut exited = Vec::new();
        for (id, child) in &mut self.children {
            if let Ok(Some(_)) = child.try_wait() {
                exited.push(id.clone());
            }
        }
        for id in exited {
            self.children.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::builtin_profiles;

    #[test]
    fn builds_commands_for_all_builtin_profiles() {
        let host = HostCapabilities {
            os: "linux".to_string(),
            arch: Arch::X86_64,
            cpu_cores: 8,
            total_memory_mb: 16384,
            free_disk_gb: 200,
            hardware_accel: Some(Acceleration::Kvm),
            qemu_x86_64: true,
            qemu_aarch64: true,
            qemu_img: true,
        };

        for profile in builtin_profiles() {
            let vm = profile.to_vm_config(
                profile.label,
                "/tmp/test.qcow2".to_string(),
                "/tmp/install.iso".to_string(),
            );
            let cmd = QemuCommand::build(&vm, &host);
            assert!(!cmd.binary.is_empty());
            assert!(cmd.args.contains(&"-machine".to_string()));
            assert!(cmd.args.contains(&"-m".to_string()));
            if profile.arch == Arch::X86_64 {
                assert_eq!(cmd.accel, Acceleration::Kvm);
            } else {
                assert_eq!(cmd.accel, Acceleration::TcgJit);
            }
        }
    }

    #[test]
    fn ios_without_jit_uses_tcg_interpreter() {
        let host = HostCapabilities {
            os: "ios".to_string(),
            arch: Arch::Aarch64,
            cpu_cores: 6,
            total_memory_mb: 6144,
            free_disk_gb: 64,
            hardware_accel: None,
            qemu_x86_64: false,
            qemu_aarch64: true,
            qemu_img: false,
        };
        let mut vm = builtin_profiles()[1].to_vm_config(
            "iPad Linux",
            "/var/mobile/disk.img".to_string(),
            String::new(),
        );
        vm.allow_jit = false;
        let cmd = QemuCommand::build(&vm, &host);
        assert_eq!(cmd.accel, Acceleration::TcgInterpreter);
        assert!(cmd.shell_line().contains("tb-size=64"));
    }
}
