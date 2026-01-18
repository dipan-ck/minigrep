use std::{env, process};

use minigrep::{Config, search};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1)
    });

    if let Err(err) = search(config)  {
         println!("Application Error: {err}");
         process::exit(1);
    }
}

