mod monitoring;
mod api;

use axum::Router;
use std::net::SocketAddr;
use tokio::time::{sleep, Duration};
use hostname::get;
use monitoring::{ProcessMonitor, SystemMonitor};
use sysinfo::{System, Networks, Disks};

#[tokio::main]
async fn main() {
    let app: Router = api::routes();

    // Lancer la boucle d’envoi en arrière-plan
    tokio::spawn(async {
        push_metrics_loop().await;
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], 9100));
    println!("Agent running on http://{}", addr);

    // axum::serve(
    //     tokio::net::TcpListener::bind(addr).await.unwrap(),
    //     app
    // )
    // .await
    // .unwrap();
    

    // Lancer le serveur HTTP
    axum::serve(
        tokio::net::TcpListener::bind(addr).await.unwrap(),
        app,
    )
    .await
    .unwrap();
}

async fn push_metrics_loop() {
    let server_url = "http://51.75.181.183:8081";
    let agent_id = get()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let client = reqwest::Client::new();

    let mut sys = System::new_all();
    let mut networks = Networks::new();
    let disks = Disks::new_with_refreshed_list();

    let mut process_monitor = ProcessMonitor::new();
    let mut system_monitor = SystemMonitor::new(&networks);

    loop {
        sys.refresh_all();
        networks.refresh();

        let processes = process_monitor
            .collect_processes(&sys)
            .unwrap_or_default();

        let system_stats =
            system_monitor.collect_stats(&sys, &networks, &disks);

        let payload = serde_json::json!({
            "processes": processes,
            "system_stats": system_stats
        });

        let _ = client
            .post(format!(
                "{}/api/agents/{}/metrics",
                server_url, agent_id
            ))
            .json(&payload)
            .send()
            .await;

        sleep(Duration::from_secs(2)).await;
    }
}

