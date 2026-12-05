use std::sync::mpsc;
use std::thread;

enum Job {
    Double(i32),
    Quit,
}

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();

    thread::spawn(move || {
        tx.send(Job::Double(3)).unwrap();
        tx.send(Job::Double(5)).unwrap();
        tx.send(Job::Quit).unwrap();
    });
    for r in rx {
        match r {
            Job::Double(n) => println!("{} * 2 = {}", n, n * 2),
            Job::Quit => {
                println!("bye");
                break;
            }
        }
    }
}
