mod models;
mod parser;
mod query;

fn main() {
    match parser::parse_file("factory.vidi") {
        Ok(program) => {
            if let Err(err) = query::run_query(&program, "sample.csv") {
                eprintln!("Query error: {err}");
            }
        }
        Err(err) => {
            eprintln!("Parse error: {err}");
        }
    }
}
