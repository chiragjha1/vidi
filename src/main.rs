mod models;
mod parser;

fn main() -> std::io::Result<()> {
    parser::parse_file("factory.vidi")?;
    Ok(())
}

