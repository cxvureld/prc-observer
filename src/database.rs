use crate::types::NodeMetrics;
use std::sync::Arc;

#[derive(Clone)]
pub struct DbManager {
    // Оборачиваем в Arc, чтобы базу можно было безопасно делить между потоками
    db: Arc<sled::Db>,
}

impl DbManager {
    /// Инициализирует базу данных в указанной папке на диске
    pub fn new(path: &str) -> Self {
        let db = sled::open(path).expect("Failed to open embedded database");
        DbManager { db: Arc::new(db) }
    }

    /// Сохраняет метрику ноды. Ключом выступает URL ноды.
    pub fn save_metrics(&self, metrics: &NodeMetrics) {
        let key = metrics.url.as_bytes();
        
        // Переводим структуру NodeMetrics в байты JSON
        if let Ok(value) = serde_json::to_vec(metrics) {
            // Записываем в Sled
            let _ = self.db.insert(key, value);
        }
    }

    /// Читает последние сохраненные метрики для конкретной ноды по её URL
    pub fn get_metrics(&self, url: &str) -> Option<NodeMetrics> {
        let key = url.as_bytes();
        
        if let Ok(Some(ivec)) = self.db.get(key) {
            // Десериализуем байты обратно в структуру Rust
            return serde_json::from_slice(&ivec).ok();
        }
        None
    }
}