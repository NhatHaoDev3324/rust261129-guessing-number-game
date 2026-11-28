mod utils;

fn main() {
    match utils::game::start_game() {
        Ok(()) => {
            println!("Game finished successfully!");
        }

        Err(error) => {
            eprintln!("Application error: {}", error);
        }
    }
}