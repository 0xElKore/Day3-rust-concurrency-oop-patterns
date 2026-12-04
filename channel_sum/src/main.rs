use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel(); // multiple producer, single consumer
    let t = thread::spawn(move || {
        for i in 1..5 {
            let tx2 = tx.clone();
            tx2.send(i).unwrap();
        }
    });

    let mut sum = 0;
    for v in rx {
        println!("got :{}", v);
        sum += v
    }
    println!("total = {}", sum);
    t.join().unwrap();
}
