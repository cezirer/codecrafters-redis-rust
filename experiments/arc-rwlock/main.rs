use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    // Arc 让多个线程共同拥有同一个 RwLock<HashMap>。
    let db = Arc::new(RwLock::new(HashMap::<String, String>::new()));

    // Arc::clone 只增加引用计数；move 把这个句柄的所有权移进线程闭包。
    let writer_db = Arc::clone(&db);
    let writer = thread::spawn(move || {
        let mut guard = writer_db.write().unwrap();
        guard.insert("k".to_string(), "v".to_string());
    });
    writer.join().unwrap();

    // 第二个线程通过另一个 Arc 句柄读取同一个 map。
    let reader_db = Arc::clone(&db);
    let reader = thread::spawn(move || {
        let guard = reader_db.read().unwrap();
        println!("{:?}", guard.get("k"));
    });
    reader.join().unwrap();
}
