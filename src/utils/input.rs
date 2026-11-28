use std::io::{self, Write};

pub fn get_input(message: &str) -> Result<String, String> {
    let mut input = String::new();

    print!("{}", message);

    io::stdout()
        .flush()
        .map_err(|error| error.to_string())?;

    io::stdin()
        .read_line(&mut input)
        .map_err(|error| error.to_string())?;

    Ok(input.trim().to_string())
}