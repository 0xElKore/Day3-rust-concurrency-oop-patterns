use std::sync::{Arc, Mutex};
use std::thread;
fn main() {
    let counter = Arc::new(Mutex::new(0));

    let mut handles = Vec::new();

    for _ in 0..10 {
        let c2 = Arc::clone(&counter);
        let t = thread::spawn(move || {
            let mut gard = c2.lock().unwrap();
            *gard += 1;
        });
        handles.push(t);
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("{}", counter.lock().unwrap());
}
