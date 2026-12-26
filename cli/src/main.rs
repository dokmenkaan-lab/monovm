mod server;

use monovm_core::{
    builtin_profiles, create_disk, DiskFormat, HostCapabilities, QemuCommand, VmStore,
};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return;
    }

    let result = match args[0].as_str() {
        "host" => cmd_host(),
        "profiles" => cmd_profiles(),
        "list" => cmd_list(),
        "create" => cmd_create(&args[1..]),
        "cmd" => cmd_show(&args[1..]),
        "delete" => cmd_delete(&args[1..]),
        "ui" => cmd_ui(&args[1..]),
        "--version" | "-V" | "version" => {
            println!("monovm {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown command '{}'. Run 'monovm help'.", other)),
    };

    if let Err(e) = result {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}

fn print_help() {
    println!(
        "MONOVM {} — Cross-Platform Virtual Machine Engine\n\
         \n\
         USAGE:\n\
         \tmonovm ui [addr]                         Launch monochrome web UI (default 127.0.0.1:7420)\n\
         \tmonovm host                              Show host OS, arch, and hypervisor capabilities\n\
         \tmonovm profiles                          List built-in guest OS profiles\n\
         \tmonovm list                              List configured virtual machines\n\
         \tmonovm create <profile> <name> [iso]     Create a VM and allocate its virtual disk\n\
         \tmonovm cmd <id>                          Print exact QEMU command for a VM\n\
         \tmonovm delete <id>                       Delete a VM configuration\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn cmd_host() -> Result<(), String> {
    let host = HostCapabilities::detect();
    println!("{}", host.to_json());
    Ok(())
}

fn cmd_profiles() -> Result<(), String> {
    for p in builtin_profiles() {
        println!(
            "{:<18} {:<10} {:>2}C {:>5}MB {:>3}GB  {}",
            p.id,
            p.arch.as_str(),
            p.default_cores,
            p.default_memory_mb,
            p.default_disk_gb,
            p.label
        );
    }
    Ok(())
}

fn cmd_list() -> Result<(), String> {
    let store = VmStore::default_store()?;
    let vms = store.list()?;
    if vms.is_empty() {
        println!("no virtual machines configured");
        return Ok(());
    }
    for vm in vms {
        println!(
            "{:<20} {:<10} {:<8} {:>2}C {:>5}MB  {}",
            vm.id,
            vm.guest_os.as_str(),
            vm.arch.as_str(),
            vm.cpu_cores,
            vm.memory_mb,
            vm.name
        );
    }
    Ok(())
}

fn cmd_create(args: &[String]) -> Result<(), String> {
    if args.len() < 2 {
        return Err("usage: monovm create <profile> <name> [iso_path]".to_string());
    }
    let profile_id = &args[0];
    let name = &args[1];
    let iso_path = args.get(2).cloned().unwrap_or_default();

    let profile = builtin_profiles()
        .into_iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| format!("unknown profile '{}'. Run 'monovm profiles'.", profile_id))?;

    let store = VmStore::default_store()?;
    let id = monovm_core::VmConfig::sanitize_id(name);
    let disk_path = store.default_disk_path(&id);
    let disk_msg = create_disk(&disk_path, profile.default_disk_gb, DiskFormat::Qcow2)?;

    let vm = profile.to_vm_config(name, disk_path.to_string_lossy().to_string(), iso_path);
    store.save(&vm)?;
    println!("created VM '{}' ({})", vm.id, disk_msg);
    Ok(())
}

fn cmd_show(args: &[String]) -> Result<(), String> {
    let id = args
        .first()
        .ok_or_else(|| "usage: monovm cmd <id>".to_string())?;
    let store = VmStore::default_store()?;
    let vm = store.load(id)?;
    let host = HostCapabilities::detect();
    let cmd = QemuCommand::build(&vm, &host);
    println!("{}", cmd.shell_line());
    Ok(())
}

fn cmd_delete(args: &[String]) -> Result<(), String> {
    let id = args
        .first()
        .ok_or_else(|| "usage: monovm delete <id>".to_string())?;
    let store = VmStore::default_store()?;
    store.delete(id)?;
    println!("deleted VM '{}'", id);
    Ok(())
}

fn cmd_ui(args: &[String]) -> Result<(), String> {
    let addr = args
        .first()
        .map(String::as_str)
        .unwrap_or("127.0.0.1:7420");
    server::serve(addr)
}
