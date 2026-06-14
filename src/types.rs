use serde::{Deserialize, Serialize};
use std::time::Duration;
use chrono::{DateTime, Utc};

// Структура для парсинга JSON-RPC ответа на запрос номера блока
#[derive(Debug, Deserialize)]
pub struct RpcResponse {
    pub jsonrpc: String,
    pub result: Option<String>, // Номер блока возвращается в HEX (например, "0x112a9b")
    pub error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

// Метрики конкретной RPC-ноды, которые мы будем собирать
#[derive(Debug, Clone, Serialize)]
pub struct NodeMetrics {
    pub url: String,
    pub is_alive: bool,
    pub latency: Duration,
    pub last_block: u64,
    pub last_checked: DateTime<Utc>,
}