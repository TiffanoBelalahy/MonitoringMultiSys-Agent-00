use axum::{routing::{get, post}, Json, Router};
use serde::Deserialize;
use crate::monitoring::{ProcessMonitor, SystemMonitor, ProcessInfo, SystemStats};
use sysinfo::{System, Networks, Disks};

pub fn routes() -> Router {
    Router::new()
        .route("/processes", get(get_processes))
        .route("/kill", post(kill_process))
}
#[derive(Deserialize)]
pub struct KillRequest {
    pub pid: u32,
}


async fn get_processes() -> Json<(Vec<ProcessInfo>, SystemStats)> {
    // --- System ---
    let mut sys = System::new_all();
    sys.refresh_all();

    // --- Networks ---
    let mut networks = Networks::new();
    networks.refresh();

    // --- Disks ---
    let disks = Disks::new_with_refreshed_list();

    // --- Process monitoring ---
    let mut process_monitor = ProcessMonitor::new();
    let processes = process_monitor
        .collect_processes(&sys)
        .unwrap_or_default();

    // --- System monitoring ---
    let mut system_monitor = SystemMonitor::new(&networks);
    let stats = system_monitor.collect_stats(&sys, &networks, &disks);

    Json((processes, stats))
}

async fn kill_process(
    Json(payload): Json<KillRequest>,
) -> Json<bool> {

    let mut sys = System::new_all();
    sys.refresh_all();

    let success = ProcessMonitor::kill_process(&sys, payload.pid);

    Json(success)
}

