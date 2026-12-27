mod server;

use monovm_core::{
    builtin_catalog, builtin_profiles, create_disk, download_iso, find_catalog_entry,
    recommend_for_host, DiskFormat, HostCapabilities, QemuCommand, VmStore,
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
        "advisor" => cmd_advisor(),
        "catalog" => cmd_catalog(),
        "install" => cmd_install(&args[1..]),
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
         \tmonovm ui [addr]                              Launch monochrome web UI (default 127.0.0.1:7420)\n\
         \tmonovm host                                   Show host OS, arch, RAM, disk, and hypervisor\n\
         \tmonovm advisor                                Show runnable OSes & recommended specs for this device\n\
         \tmonovm catalog                                List downloadable OS images\n\
         \tmonovm install <catalog-id> [name] [iso-url]  Download OS ISO and create VM with recommended specs\n\
         \tmonovm profiles                               List built-in guest OS profiles\n\
         \tmonovm list                                   List configured virtual machines\n\
         \tmonovm create <profile> <name> [iso]          Create a VM and allocate its virtual disk\n\
         \tmonovm cmd <id>                               Print exact QEMU command for a VM\n\
         \tmonovm delete <id>                            Delete a VM configuration\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn cmd_host() -> Result<(), String> {
    let host = HostCapabilities::detect();
    println!("{}", host.to_json());
    Ok(())
}

fn cmd_advisor() -> Result<(), String> {
    let host = HostCapabilities::detect();
    println!(
        "HOST: {} / {} / {} CORE / {} MB RAM / {} GB FREE / {}\n",
        host.os,
        host.arch.as_str(),
        host.cpu_cores,
        host.total_memory_mb,
        host.free_disk_gb,
        host.hardware_accel.map(|a| a.as_str()).unwrap_or("tcg")
    );
    println!(
        "{:<18} {:<16} {:<10} {:>16}  {}",
        "ID", "UYUMLULUK", "MOTOR", "ÖNERİLEN SPEC", "AÇIKLAMA"
    );
    for rec in recommend_for_host(&host) {
        let spec = format!(
            "{}C/{}M/{}G",
            rec.recommended_cores, rec.recommended_ram_mb, rec.recommended_disk_gb
        );
        println!(
            "{:<18} {:<16} {:<10} {:>16}  {}",
            rec.catalog.id,
            rec.tier.label_tr(),
            rec.accel.as_str(),
            spec,
            rec.reason
        );
    }
    Ok(())
}

fn cmd_catalog() -> Result<(), String> {
    for c in builtin_catalog() {
        let kind = if c.direct_iso { "DIRECT-ISO" } else { "PORTAL" };
        println!(
            "{:<18} {:<8} {:>5}MB  {:<10} {}",
            c.id,
            c.arch.as_str(),
            c.approx_size_mb,
            kind,
            c.name
        );
    }
    Ok(())
}

fn cmd_install(args: &[String]) -> Result<(), String> {
    let cat_id = args
        .first()
        .ok_or_else(|| "usage: monovm install <catalog-id> [vm-name] [custom-iso-url]".to_string())?;
    let entry = find_catalog_entry(cat_id)
        .ok_or_else(|| format!("unknown catalog id '{}'. Run 'monovm catalog'.", cat_id))?;

    let host = HostCapabilities::detect();
    let rec = recommend_for_host(&host)
        .into_iter()
        .find(|r| r.catalog.id == entry.id)
        .ok_or_else(|| "advisor entry not found".to_string())?;

    let profile = builtin_profiles()
        .into_iter()
        .find(|p| p.id == entry.profile_id)
        .ok_or_else(|| format!("profile '{}' not found", entry.profile_id))?;

    let vm_name = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| format!("{}-vm", entry.id));
    let custom_url = args.get(2).cloned();

    let store = VmStore::default_store()?;
    let iso_path = if let Some(url) = custom_url {
        println!("downloading custom image {} ...", url);
        let p = download_iso(&store, &url, entry.filename)?;
        p.to_string_lossy().to_string()
    } else if entry.direct_iso {
        println!(
            "downloading {} (~{} MB) from {} ...",
            entry.name, entry.approx_size_mb, entry.download_url
        );
        let p = download_iso(&store, entry.download_url, entry.filename)?;
        p.to_string_lossy().to_string()
    } else {
        println!(
            "note: {} requires official portal download ({}). Creating VM with recommended specs so you can attach the ISO.",
            entry.name, entry.download_url
        );
        String::new()
    };

    let id = monovm_core::VmConfig::sanitize_id(&vm_name);
    let disk_path = store.default_disk_path(&id);
    let disk_msg = create_disk(&disk_path, rec.recommended_disk_gb, DiskFormat::Qcow2)?;

    let mut vm = profile.to_vm_config(&vm_name, disk_path.to_string_lossy().to_string(), iso_path);
    vm.cpu_cores = rec.recommended_cores;
    vm.memory_mb = rec.recommended_ram_mb;
    vm.disk_size_gb = rec.recommended_disk_gb;
    store.save(&vm)?;

    println!(
        "installed VM '{}' ({}C / {}MB / {}GB) — {}",
        vm.id, vm.cpu_cores, vm.memory_mb, vm.disk_size_gb, disk_msg
    );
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
