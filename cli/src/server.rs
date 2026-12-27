use monovm_core::json::{escape_json, parse_flat_object};
use monovm_core::profiles::profiles_to_json;
use monovm_core::{
    advisor_to_json, builtin_profiles, catalog_to_json, create_disk, download_iso,
    find_catalog_entry, recommend_for_host, DiskFormat, HostCapabilities, QemuCommand, VmConfig,
    VmRuntime, VmStore,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

const UI_HTML: &str = include_str!("ui.html");

#[derive(Clone)]
struct InstallJob {
    id: String,
    os_name: String,
    status: String,
    detail: String,
}

impl InstallJob {
    fn to_json(&self) -> String {
        format!(
            "{{\"id\":{},\"os_name\":{},\"status\":{},\"detail\":{}}}",
            escape_json(&self.id),
            escape_json(&self.os_name),
            escape_json(&self.status),
            escape_json(&self.detail)
        )
    }
}

type JobMap = Arc<Mutex<BTreeMap<String, InstallJob>>>;

pub fn serve(addr: &str) -> Result<(), String> {
    let listener =
        TcpListener::bind(addr).map_err(|e| format!("failed to bind {}: {}", addr, e))?;
    let store = Arc::new(VmStore::default_store()?);
    let runtime = Arc::new(Mutex::new(VmRuntime::new()));
    let host = Arc::new(HostCapabilities::detect());
    let jobs: JobMap = Arc::new(Mutex::new(BTreeMap::new()));

    println!("monovm ui listening on http://{}", addr);

    for stream in listener.incoming().flatten() {
        let store = Arc::clone(&store);
        let runtime = Arc::clone(&runtime);
        let host = Arc::clone(&host);
        let jobs = Arc::clone(&jobs);
        std::thread::spawn(move || {
            handle_connection(stream, &store, &runtime, &host, &jobs);
        });
    }
    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    store: &Arc<VmStore>,
    runtime: &Mutex<VmRuntime>,
    host: &Arc<HostCapabilities>,
    jobs: &JobMap,
) {
    let mut buf = vec![0u8; 65536];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let request_line = match lines.next() {
        Some(l) => l,
        None => return,
    };
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");
    let body = req
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .trim_end_matches('\0');

    let (status, content_type, resp_body) = route(method, path, body, store, runtime, host, jobs);
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        content_type,
        resp_body.len(),
        resp_body
    );
    let _ = stream.write_all(response.as_bytes());
}

fn route(
    method: &str,
    path: &str,
    body: &str,
    store: &Arc<VmStore>,
    runtime: &Mutex<VmRuntime>,
    host: &Arc<HostCapabilities>,
    jobs: &JobMap,
) -> (&'static str, &'static str, String) {
    match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", UI_HTML.to_string()),
        ("GET", "/api/host") => ("200 OK", "application/json", host.to_json()),
        ("GET", "/api/advisor") => ("200 OK", "application/json", advisor_to_json(host)),
        ("GET", "/api/catalog") => ("200 OK", "application/json", catalog_to_json()),
        ("GET", "/api/profiles") => ("200 OK", "application/json", profiles_to_json()),
        ("GET", "/api/jobs") => {
            let guard = jobs.lock().unwrap();
            let list: Vec<String> = guard.values().map(|j| j.to_json()).collect();
            ("200 OK", "application/json", format!("[{}]", list.join(",")))
        }
        ("POST", "/api/install") => start_install_job(body, store, host, jobs),
        ("GET", "/api/vms") => match store.list() {
            Ok(vms) => {
                let mut rt = runtime.lock().unwrap();
                let running = rt.running_ids();
                let items: Vec<String> = vms
                    .iter()
                    .map(|v| {
                        let is_run = running.contains(&v.id);
                        let base = v.to_json();
                        format!("{},\"running\":{}}}", &base[..base.len() - 1], is_run)
                    })
                    .collect();
                (
                    "200 OK",
                    "application/json",
                    format!("[{}]", items.join(",")),
                )
            }
            Err(e) => (
                "500 Internal Server Error",
                "application/json",
                format!("{{\"error\":{}}}", escape_json(&e)),
            ),
        },
        ("POST", "/api/vms") => match VmConfig::from_json(body) {
            Ok(mut vm) => {
                if vm.disk_path.is_empty() {
                    let disk = store.default_disk_path(&vm.id);
                    vm.disk_path = disk.to_string_lossy().to_string();
                }
                let _ = create_disk(&vm.disk_path, vm.disk_size_gb, DiskFormat::Qcow2);
                match store.save(&vm) {
                    Ok(()) => ("201 Created", "application/json", vm.to_json()),
                    Err(e) => (
                        "500 Internal Server Error",
                        "application/json",
                        format!("{{\"error\":{}}}", escape_json(&e)),
                    ),
                }
            }
            Err(e) => (
                "400 Bad Request",
                "application/json",
                format!("{{\"error\":{}}}", escape_json(&e)),
            ),
        },
        _ if path.starts_with("/api/vms/") => {
            let rest = &path["/api/vms/".len()..];
            let segs: Vec<&str> = rest.split('/').collect();
            let id = segs[0];
            if method == "DELETE" && segs.len() == 1 {
                let _ = runtime.lock().unwrap().stop(id);
                let _ = store.delete(id);
                return ("200 OK", "application/json", "{\"ok\":true}".to_string());
            }
            if method == "GET" && segs.len() == 2 && segs[1] == "command" {
                return match store.load(id) {
                    Ok(vm) => (
                        "200 OK",
                        "application/json",
                        QemuCommand::build(&vm, host).to_json(),
                    ),
                    Err(e) => (
                        "404 Not Found",
                        "application/json",
                        format!("{{\"error\":{}}}", escape_json(&e)),
                    ),
                };
            }
            if method == "POST" && segs.len() == 2 && segs[1] == "start" {
                return match store.load(id) {
                    Ok(vm) => match runtime.lock().unwrap().start(&vm, host) {
                        Ok(pid) => (
                            "200 OK",
                            "application/json",
                            format!("{{\"message\":\"started pid {}\"}}", pid),
                        ),
                        Err(e) => (
                            "400 Bad Request",
                            "application/json",
                            format!("{{\"error\":{}}}", escape_json(&e)),
                        ),
                    },
                    Err(e) => (
                        "404 Not Found",
                        "application/json",
                        format!("{{\"error\":{}}}", escape_json(&e)),
                    ),
                };
            }
            if method == "POST" && segs.len() == 2 && segs[1] == "stop" {
                return match runtime.lock().unwrap().stop(id) {
                    Ok(()) => (
                        "200 OK",
                        "application/json",
                        "{\"message\":\"stopped\"}".to_string(),
                    ),
                    Err(e) => (
                        "400 Bad Request",
                        "application/json",
                        format!("{{\"error\":{}}}", escape_json(&e)),
                    ),
                };
            }
            (
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}".to_string(),
            )
        }
        _ => (
            "404 Not Found",
            "application/json",
            "{\"error\":\"not found\"}".to_string(),
        ),
    }
}

fn start_install_job(
    body: &str,
    store: &Arc<VmStore>,
    host: &Arc<HostCapabilities>,
    jobs: &JobMap,
) -> (&'static str, &'static str, String) {
    let map = match parse_flat_object(body) {
        Ok(m) => m,
        Err(e) => {
            return (
                "400 Bad Request",
                "application/json",
                format!("{{\"error\":{}}}", escape_json(&e)),
            )
        }
    };
    let catalog_id = match map.get("catalog_id") {
        Some(id) if !id.is_empty() => id.clone(),
        _ => {
            return (
                "400 Bad Request",
                "application/json",
                "{\"error\":\"catalog_id gerekli\"}".to_string(),
            )
        }
    };
    let entry = match find_catalog_entry(&catalog_id) {
        Some(e) => e,
        None => {
            return (
                "404 Not Found",
                "application/json",
                "{\"error\":\"katalog girdisi bulunamadı\"}".to_string(),
            )
        }
    };

    let vm_name = map
        .get("name")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}-vm", entry.id));
    let custom_url = map
        .get("custom_url")
        .cloned()
        .filter(|s| !s.is_empty());

    let rec = match recommend_for_host(host)
        .into_iter()
        .find(|r| r.catalog.id == entry.id)
    {
        Some(r) => r,
        None => {
            return (
                "500 Internal Server Error",
                "application/json",
                "{\"error\":\"öneri hesaplanamadı\"}".to_string(),
            )
        }
    };

    let job_id = VmConfig::sanitize_id(&vm_name);
    {
        let mut guard = jobs.lock().unwrap();
        guard.insert(
            job_id.clone(),
            InstallJob {
                id: job_id.clone(),
                os_name: entry.name.to_string(),
                status: "downloading".to_string(),
                detail: if custom_url.is_some() || entry.direct_iso {
                    format!("{} indiriliyor (~{} MB)...", entry.name, entry.approx_size_mb)
                } else {
                    format!("{} için önerilen VM hazırlanıyor...", entry.name)
                },
            },
        );
    }

    let store_bg = Arc::clone(store);
    let jobs_bg = Arc::clone(jobs);
    let job_id_bg = job_id.clone();

    std::thread::spawn(move || {
        let iso_res = if let Some(url) = custom_url {
            download_iso(&store_bg, &url, entry.filename).map(|p| p.to_string_lossy().to_string())
        } else if entry.direct_iso {
            download_iso(&store_bg, entry.download_url, entry.filename)
                .map(|p| p.to_string_lossy().to_string())
        } else {
            Ok(String::new())
        };

        match iso_res {
            Ok(iso_path) => {
                if let Some(profile) = builtin_profiles()
                    .into_iter()
                    .find(|p| p.id == entry.profile_id)
                {
                    let disk_path = store_bg.default_disk_path(&job_id_bg);
                    let _ = create_disk(&disk_path, rec.recommended_disk_gb, DiskFormat::Qcow2);
                    let mut vm = profile.to_vm_config(
                        &vm_name,
                        disk_path.to_string_lossy().to_string(),
                        iso_path.clone(),
                    );
                    vm.cpu_cores = rec.recommended_cores;
                    vm.memory_mb = rec.recommended_ram_mb;
                    vm.disk_size_gb = rec.recommended_disk_gb;
                    let _ = store_bg.save(&vm);

                    let detail = if iso_path.is_empty() {
                        format!(
                            "Hazır ({}C/{}MB/{}GB). Resmi sayfadan ISO indirip bağlayın: {}",
                            vm.cpu_cores, vm.memory_mb, vm.disk_size_gb, entry.download_url
                        )
                    } else {
                        format!(
                            "Kuruluma hazır ({}C/{}MB/{}GB) · ISO: {}",
                            vm.cpu_cores, vm.memory_mb, vm.disk_size_gb, entry.filename
                        )
                    };
                    let mut guard = jobs_bg.lock().unwrap();
                    if let Some(j) = guard.get_mut(&job_id_bg) {
                        j.status = "ready".to_string();
                        j.detail = detail;
                    }
                }
            }
            Err(err) => {
                let mut guard = jobs_bg.lock().unwrap();
                if let Some(j) = guard.get_mut(&job_id_bg) {
                    j.status = "error".to_string();
                    j.detail = err;
                }
            }
        }
    });

    (
        "202 Accepted",
        "application/json",
        format!(
            "{{\"job_id\":{},\"message\":\"kurulum başlatıldı\"}}",
            escape_json(&job_id)
        ),
    )
}
