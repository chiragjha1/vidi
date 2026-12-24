use crate::models::Region;
use std::fs;

pub fn parse_file(path: &str) -> std::io::Result<()> {
    let contents = fs::read_to_string(path)?;
    println!("{contents}");
    Ok(())
}