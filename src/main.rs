mod types;
mod network;
mod database; // <-- Подключили новый модуль

use database::DbManager;

#[tokio::main]
async fn main() {
    println!("=== Web3 RPC Observer: Multi-Threading Pool with DB ===");

    // Инициализируем базу. В корне проекта создастся папка "rpc_metrics_db"
    let db_manager = DbManager::new("rpc_metrics_db");

    let nodes_to_check = vec![
        "https://arb1.arbitrum.io/rpc".to_string(),
        "https://eth.llamarpc.com".to_string(),
        "https://rpc.ankr.com/eth".to_string(),
    ];

    println!("Starting concurrent health checks...");
    let metrics_pool = network::check_all_nodes(nodes_to_check).await;

    println!("\nSaving results to embedded database...");
    for metrics in &metrics_pool {
        db_manager.save_metrics(metrics);
    }

    println!("\nReading back from database to verify data persistence:");
    println!("================ DATABASE CACHE ================");
    
    // Пытаемся достать из кэша данные по конкретному URL
    if let Some(cached) = db_manager.get_metrics("https://arb1.arbitrum.io/rpc") {
        println!("🟢 [FROM CACHE] | URL: {}", cached.url);
        println!("Latency: {:?}", cached.latency);
        println!("Last Block: {}", cached.last_block);
        println!("Saved at: {}", cached.last_checked);
    } else {
        println!("❌ No cached data found!");
    }
    println!("================================================");
}