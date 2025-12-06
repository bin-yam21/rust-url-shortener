use std::fs::{self, OpenOptions};
use std::io::Write;
use std::mem::drop;
use std::collections::HashMap;
use rand::{distr::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
struct UrlEntry {
    original_url: String,
    hits: u32,
}

type Db = HashMap<String, UrlEntry>;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let command = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let db_file = "data.json";

    // Load DB (handle error gracefully)
    let mut db = match load_database(db_file) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to load database: {}. Starting with empty DB.", e);
            HashMap::new()
        }
    };

    match command {
        "add" => {
            let url_str = match args.get(2) {
                Some(u) => u,
                None => {
                    eprintln!("add requires a URL argument");
                    return;
                }
            };
            // let is_url_already_stored = check(&url_str, db_file);
            
            let is_url_already_stored = db.values().any(|entry| entry.original_url == *url_str);

            if is_url_already_stored {
                println!("Url already stored");
                return;
            }

            // Basic validation
            if Url::parse(url_str).is_err() {
                eprintln!("Provided string is not a valid URL: {}", url_str);
                return;
            }

            // Try to generate a unique code (retry up to N times)
            let mut code;
            let max_retries = 5;
            let mut tries = 0;
            loop {
                code = generate_code(6);
                if !db.contains_key(&code) {
                    break;
                }
                tries += 1;
                if tries >= max_retries {
                    eprintln!("Failed to generate a unique code after {} tries", max_retries);
                    return;
                }
            }

            db.insert(
                code.clone(),
                UrlEntry {
                    original_url: url_str.to_string(),
                    hits: 0,
                },
            );

            if let Err(e) = save_database(db_file, &db) {
                eprintln!("Failed to save database: {}", e);
                return;
            }

            println!("Short URL code generated: {}", code);
        }

        "get" => {
            let code = match args.get(2) {
                Some(c) => c,
                None => {
                    eprintln!("get requires a code argument");
                    return;
                }
            };


           if let Some(entry) = db.get_mut(code) {
    entry.hits = entry.hits.saturating_add(1);
    let original = entry.original_url.clone(); // clone data you need
    let hits = entry.hits;
    let _ = drop(entry); // release the mutable borrow here
    if let Err(e) = save_database(db_file, &db) {
        eprintln!("Failed to save database: {}", e);
    }
    println!("Original URL: {}", original);
    println!("Hits: {}", hits);
} else {
    println!("Code not found!");
}
        }

        "list" => {
            for (code, entry) in db.iter() {
                println!("{} -> {} (hits: {})", code, entry.original_url, entry.hits);
            }
        }

      "delete" => {
    let code = match args.get(2) {
        Some(c) => c,
        None => {
            println!("delete requires a short code");
            return;
        }
    };

    if db.remove(code).is_some() {
        println!("Deleted {}", code);
        let _ = save_database(db_file, &db);
    } else {
        println!("Code not found!");
    }
}


        _ => {
            print_usage();
        }
    }
}

fn print_usage() {
    println!("Usage:");
    println!("  add <url>");
    println!("  get <code>");
    println!("  list");
}

fn generate_code(len: usize) -> String {
    // Uses Alphanumeric distribution (letters + numbers)
    let mut rng = rand::rng();
    std::iter::repeat(())
        .map(|()| rng.sample(Alphanumeric) as char)
        .take(len)
        .collect()
}

fn load_database(path: &str) -> Result<Db, Box<dyn std::error::Error>> {
    let file = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(e) => return Err(Box::new(e)),
    };
    let map: Db = serde_json::from_str(&file)?;
    Ok(map)
}

fn save_database(path: &str, db: &Db) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(db)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}
