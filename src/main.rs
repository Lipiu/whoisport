use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();   
    let port_str = match args.get(1).map(|s| s.trim()) {
        Some(p) if !p.is_empty() => p,
        _ => {
            eprintln!("Error: please enter a port, e.g. `cargo run -- 8080`");
            process::exit(1);
        }
    };

    let port: u16 = match port_str.parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid port (0-65535)", port_str);
            process::exit(1);
        }
    };

    let listeners = match listeners::get_process_by_port(port, listeners::Protocol::TCP) {
        Ok(set) => set,
        Err(e) => {
            eprintln!("Error: {} {}", e, port);
            process::exit(1);
        }
    };

    println!("{listeners}");    
}