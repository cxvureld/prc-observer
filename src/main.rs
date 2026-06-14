mod types;
mod network;

#[tokio::main]
async fn main() {
    println!("=== Web3 RPC Observer: Multi-Threading Pool ===");

    // Список нод: быстрые, медленные и одна мертвая для проверки таймаута
    let nodes_to_check = vec![
        "https://arb1.arbitrum.io/rpc".to_string(),          // Arbitrum
        "https://eth.llamarpc.com".to_string(),             // Ethereum Llama
        "https://rpc.ankr.com/eth".to_string(),             // Ankr
        "https://this-is-a-dead-rpc-node.com".to_string(),  // Мертвая нода
    ];

    println!("Starting concurrent health checks for {} nodes...", nodes_to_check.len());
    
    // Запускаем наш многопоточный движок
    let metrics_pool = network::check_all_nodes(nodes_to_check).await;

    println!("\n================ POOL REPORT ================");
    for metrics in metrics_pool {
        if metrics.is_alive {
            println!(
                "🟢 [ONLINE] | Latency: {:7?} | Block: {:10} | URL: {}",
                metrics.latency, metrics.last_block, metrics.url
            );
        } else {
            println!("🔴 [DEAD]   | Latency: {:7?} | URL: {}", metrics.latency, metrics.url);
        }
    }
    println!("=============================================");
}