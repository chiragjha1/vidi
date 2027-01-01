mod models;
mod parser;
mod query;
mod sensor;
mod video;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage:");
        eprintln!("  cargo run -- scan <program.vidi> <video.mp4>");
        eprintln!("  cargo run -- query <program.vidi> <measurements.csv>");
        return;
    }

    let command = args[1].as_str();
    let program_path = args[2].as_str();
    let input_path = args[3].as_str();

    let program = match parser::parse_file(program_path) {
        Ok(p) => p,
        Err(err) => {
            eprintln!("Parse error: {err}");
            return;
        }
    };

    let result = match command {
        "scan" => video::scan_video(&program, input_path, "measurements.csv"),
        "query" => query::run_query(&program, input_path),
        other => Err(format!("Unknown command '{other}'. Use 'scan' or 'query'.")),
    };

    if let Err(err) = result {
        eprintln!("Error: {err}");
    }
}