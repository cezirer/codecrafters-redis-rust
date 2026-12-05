use std::collections::HashMap;
use std::sync::RwLock;
use std::time::Instant;
pub struct DbValue {
    pub data: Vec<u8>,
    pub expires_at: Option<Instant>,
}
pub struct Db {
    // 注意要声明pub
    pub kv_store: RwLock<HashMap<String, DbValue>>,
}

impl Db {
    pub fn new() -> Self {
        Self {
            kv_store: RwLock::new(HashMap::new()),
        }
    }
}
