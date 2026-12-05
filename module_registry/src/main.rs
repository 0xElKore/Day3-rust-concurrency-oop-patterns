use std::collections::HashMap;
use std::env;

trait Module {
    fn run(&self, arg: &str);
}

struct Upper;
struct Reverse;

impl Module for Upper {
    fn run(&self, arg: &str) {
        println!("upper({}) -> {}", arg, arg.to_uppercase());
    }
}
impl Module for Reverse {
    fn run(&self, arg: &str) {
        println!(
            "reverse({}) -> {}",
            arg,
            arg.chars().rev().collect::<String>()
        );
    }
}
fn main() {
    let mut args = env::args().collect::<Vec<String>>();
    if args.len() != 3 {
        eprintln!("./{} Upper/Reverse -string", args[0]);
        return;
    }

    let search_module = args.remove(1);
    let mut modules: HashMap<String, Box<dyn Module>> = HashMap::new();
    modules.insert("upper".to_string(), Box::new(Upper));
    modules.insert("reverse".to_string(), Box::new(Reverse));

    if modules.contains_key(&search_module) {
        let module = modules.get(&search_module).unwrap();
        module.run(args[1].as_str());
        return;
    }

    eprintln!("error: unknown module '{}'", search_module);
}
