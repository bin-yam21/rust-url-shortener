use std::{collections::HashMap, env::{self, Args}, fs};
use rand::Rng;
#[derive(Debug)]
struct UrlEntry {
    original_url: String,
    hits: u32,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        println!("invalid number of arguments try to add or get");
        return;
    }

    let command = &args[1];
    let argument = &args[2];

    match command.as_str() {
        "add" => {}
        "get" => {}
        _ => {
            println!("unknown command")
        }
    }
}

fn generate_code() -> String {
     let chars = "abcdefghijklmnopqrstuvwxyz0123456789";
     let mut rng = rand::rng();

     (0..6).map(|_| chars.chars().nth(rng.random_range(0..chars.len())).unwrap()).collect()
}

// fn load_database() -> HashMap<String , UrlEntry> {
//     let file = fs::read_to_string("data.json").unwrap_or("{}".to_string());
//     serde_json::from_str(&file).unwrap_or(HashMap:: new())
// }