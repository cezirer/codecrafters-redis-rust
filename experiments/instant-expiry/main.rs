use std::time::{Duration, Instant};

fn main() {
    let deadline = Instant::now() + Duration::from_millis(200);
    let no_expiry: Option<Instant> = None;

    println!("before: {}", Instant::now() >= deadline);
    println!("none: {}", no_expiry.is_some_and(|t| Instant::now() >= t));

    std::thread::sleep(Duration::from_millis(300));
    println!("after: {}", Instant::now() >= deadline);
}
