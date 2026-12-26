use monovm_core::json::escape_json;
use monovm_core::profiles::profiles_to_json;
use monovm_core::{
    create_disk, DiskFormat, HostCapabilities, QemuCommand, VmConfig, VmRuntime, VmStore,
};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

const UI_HTML: &str = include_str!("ui.html");

pub fn serve(addr: &str) -> Result<(), String> {
    let listener =
        TcpListener::bind(addr).map_err(|e| format!("failed to bind {}: {}", addr, e))?;
    let store = Arc::new(VmStore::default_store()?);
    let runtime = Arc::new(Mutex::new(VmRuntime::new()));
    let host = Arc::new(HostCapabilities::detect());

    println!("monovm ui listening on http://{}", addr);

    for stream in listener.incoming().flatten() {
        let store = Arc::clone(&store);
        let runtime = Arc::clone(&runtime);
        let host = Arc::clone(&host);
        std::thread::spawn(move || {
            handle_connection(stream, &store, &runtime, &host);
        });
    }
    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    store: &VmStore,
    runtime: &Mutex<VmRuntime>,
    host: &HostCapabilities,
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

    let (status, content_type, resp_body) = route(method, path, body, store, runtime, host);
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
    store: &VmStore,
    runtime: &Mutex<VmRuntime>,
    host: &HostCapabilities,
) -> (&'static str, &'static str, String) {
    match (method, path) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", UI_HTML.to_string()),
        ("GET", "/api/host") => ("200 OK", "application/json", host.to_json()),
        ("GET", "/api/profiles") => ("200 OK", "application/json", profiles_to_json()),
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
