use serde::{Deserialize, Serialize};
use std::time::Duration;
use chrono::{DateTime, Utc};

// Структура для парсинга JSON-RPC ответа на запрос номера блока
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct RpcResponse {
    pub jsonrpc: String,
    pub result: Option<String>,
    pub error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

// Метрики конкретной RPC-ноды
// Добавили Deserialize в макрос derive ниже, чтобы базу данных не штормило
#[derive(Debug, Clone, Serialize, Deserialize)] 
pub struct NodeMetrics {
    pub url: String,
    pub is_alive: bool,
    pub latency: Duration,
    pub last_block: u64,
    pub last_checked: DateTime<Utc>,
}