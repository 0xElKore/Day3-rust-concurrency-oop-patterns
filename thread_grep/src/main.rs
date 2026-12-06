use std::env;
use std::fs;
use std::sync::mpsc;
use std::thread;

struct Config {
    query: String,
    path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &str> {
        if args.len() != 3 {
            Err("query pathname")
        } else {
            Ok(Config {
                query: args[1].clone(),
                path: args[2].clone(),
            })
        }
    }
}

fn main() {
    let ignore_case: bool = env::var("IGNORE_CASE").map_or(false, |val| val != "0");

    let args: Vec<String> = std::env::args().collect();

    let config: Config = match Config::build(&args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("{}", e);
            return;
        }
    };
    let query = config.query.clone();

    let content = match fs::read_to_string(&config.path) {
        Ok(n) => n,
        Err(_) => {
            eprintln!("error: cannot read file '{}'", config.path);
            return;
        }
    };

    let mut first_half: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let second_half = first_half.split_off(first_half.len() / 2);

    let (tx, rx) = mpsc::channel();
    let tx_clone = tx.clone();

    thread::spawn(move || {
        let lines = search(first_half, &config.query, ignore_case);
        tx.send(lines).unwrap();
    });
    thread::spawn(move || {
        let lines = search(second_half, &query, ignore_case);
        tx_clone.send(lines).unwrap();
    });

    let mut results = Vec::new();
    for r in rx {
        results.extend(r);
    }

    results.sort();
    for line in &results {
        println!("{}", line);
    }
    println!("{} matches", results.len());
}

fn search(lines: Vec<String>, query: &str, ignore_case: bool) -> Vec<String> {
    let mut foundlines: Vec<String> = Vec::new();
    if ignore_case {
        let query_lower = query.to_lowercase();
        for line in lines {
            if line.to_lowercase().contains(&query_lower) {
                foundlines.push(line);
            }
        }
    } else {
        for line in lines {
            if line.contains(query) {
                foundlines.push(line);
            }
        }
    }

    foundlines
}
