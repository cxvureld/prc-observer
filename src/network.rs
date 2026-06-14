use crate::types::{NodeMetrics, RpcResponse};
use std::time::Instant;
use chrono::Utc;
use serde_json::json;
use tokio::sync::mpsc;

/// Проверяет состояние одной конкретной RPC-ноды
pub async fn crate_node_checker(url: &str) -> NodeMetrics {
    let client = reqwest::Client::new();
    
    // Формируем стандартный JSON-RPC запрос для Ethereum
    let payload = json!({
        "jsonrpc": "2.0",
        "method": "eth_blockNumber",
        "params": [],
        "id": 1
    });

    let start = Instant::now();
    
    // Делаем запрос с таймаутом в 3 секунды, чтобы не зависать на мертвых нодах
    let response = client.post(url)
        .json(&payload)
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await;

    let latency = start.elapsed();

    match response {
        Ok(res) => {
            if let Ok(rpc_res) = res.json::<RpcResponse>().await {
                if let Some(block_hex) = rpc_res.result {
                    // Декодируем HEX (убираем "0x" и парсим в u64)
                    let block_str = block_hex.trim_start_matches("0x");
                    if let Ok(block_num) = u64::from_str_radix(block_str, 16) {
                        return NodeMetrics {
                            url: url.to_string(),
                            is_alive: true,
                            latency,
                            last_block: block_num,
                            last_checked: Utc::now(),
                        };
                    }
                }
            }
            // Если статус 200, но внутри ошибка RPC
            NodeMetrics::fallback_error(url, latency)
        }
        Err(_) => NodeMetrics::fallback_error(url, latency),
    }
}

/// Функция запускает параллельный опрос всех переданных нод.
/// Использует MPSC-канал для сбора метрик по мере их готовности.
pub async fn check_all_nodes(urls: Vec<String>) -> Vec<NodeMetrics> {
    // Создаем асинхронный канал. Размер буфера равен количеству нод.
    let (tx, mut rx) = mpsc::channel(urls.len());
    let mut results = Vec::with_capacity(urls.len());

    // Перебираем URL и для каждого запускаем отдельную задачу в бэкграунде Tokio
    for url in urls {
        let tx_clone = tx.clone();
        
        tokio::spawn(async move {
            let metrics = crate_node_checker(&url).await;
            // Отправляем результат обратно в главный поток
            let _ = tx_clone.send(metrics).await;
        });
    }

    // Важный нюанс: дропаем изначальный передатчик.
    // Если этого не сделать, цикл rx.recv() ниже зависнет навсегда.
    drop(tx);

    // Собираем метрики из канала по мере того, как ноды отвечают
    while let Some(metrics) = rx.recv().await {
        results.push(metrics);
    }

    results
}

// Вспомогательный метод для обработки ошибок в типах данных
impl NodeMetrics {
    fn fallback_error(url: &str, latency: std::time::Duration) -> Self {
        NodeMetrics {
            url: url.to_string(),
            is_alive: false,
            latency,
            last_block: 0,
            last_checked: Utc::now(),
        }
    }
}