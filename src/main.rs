use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();   
    let port_str = match args.get(1).map(|s| s.trim()) {
        Some(p) if !p.is_empty() => p,
        _ => {
            eprintln!("Command format: whoisport [port]");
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

    let tcp = listeners::get_process_by_port(port, listeners::Protocol::TCP);
    let udp = listeners::get_process_by_port(port, listeners::Protocol::UDP);

    match (tcp, udp) {
        (Ok(tcp), Ok(udp)) => {
            println!("TCP {tcp}");
            println!("UDP {udp}");
        }
        (Ok(tcp), Err(_)) => println!("TCP {tcp}"),
        (Err(_), Ok(udp)) => println!("UDP, {udp}"),
        (Err(e), Err(_)) if e.to_string().contains("inode") => {
            eprintln!("Port {port} is in use, but its owner can't be read. Try sudo.");
            process::exit(1);
        }
        (Err(_), Err(_)) => println!("Nothing is listening on port {port}"),
    }
}