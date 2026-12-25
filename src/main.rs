#![forbid(unsafe_code)]
use std::io::IsTerminal;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = if args == ["mcp"] {
        ideate::agent::serve(std::io::stdin().lock(), std::io::stdout().lock())
    } else {
        ideate::dispatch(&args).map(|s| {
            let kept = cfg!(windows) && !std::io::stdout().is_terminal();
            let s = if kept { ideate::ascii_json(&s) } else { s };
            if !s.is_empty() {
                println!("{s}")
            }
        })
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(if e.starts_with("No documented") { 3 } else { 2 })
    }
}
