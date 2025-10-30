

use std::env;
use std::process;
use std::fs;
use std::error::Error;
use minigrep_practice::search;
use minigrep_practice::search_case_insensitive;
fn main() {

    // let args : Vec<String> = env::args().collect();
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        println!("{}", err);
        process::exit(1)
    });

    if let Err(e) = run(config) {
        println!("{}", e);
        process::exit(1)
    }
    
}

struct Config {
    query : String,
    file_path : String,
    ignore_case: bool
}

impl Config {
    fn build(mut args : impl Iterator<Item = String> 
        ) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("didnt get a query string")
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("didnt get a file path")
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {query, file_path, ignore_case})
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results : Box<dyn Iterator<Item = &str>> = if config.ignore_case {
        Box::new(search_case_insensitive(&config.query, &contents))
    } else {
        Box::new(search(&config.query, &contents))
    };

    println!("hai");

    // let mut res = 0;
    for _line in results {
        // println!("{}", line);
        // res += 1;
    }
    // println!("{res}");
    Ok(())
}

