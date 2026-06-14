mod types;
mod network;

#[tokio::main]
async fn main() {
    println!("=== Web3 RPC Observer Core Initialized ===");

    // Возьмем для теста публичную ноду Arbitrum One (они обычно быстрые)
    let test_url = "https://arb1.arbitrum.io/rpc";
    
    println!("Checking node: {}", test_url);
    let metrics = network::crate_node_checker(test_url).await;

    println!("\n--- Results ---");
    println!("URL: {}", metrics.url);
    println!("Alive: {}", metrics.is_alive);
    println!("Latency: {:?}", metrics.latency);
    println!("Latest Block: {}", metrics.last_block);
    println!("Checked at: {}", metrics.last_checked);
}