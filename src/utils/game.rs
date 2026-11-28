pub fn start_game() -> Result<(), String> {
    let secret_number: u32 = rand::random_range(1..=100);
    let mut attempts: u32 = 0;

    println!("================================");
    println!("       GUESSING NUMBER GAME");
    println!("================================");

    loop {
        let input = match super::input::get_input("\nEnter your number: ") {
            Ok(value) => value,
            Err(error) => return Err(error),
        };

        let guess: u32 = match input.parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Invalid input! Please enter a number.");
                continue;
            }
        };

        if !(1..=100).contains(&guess) {
            println!("Please enter a number between 1 and 100.");
            continue;
        }

        attempts += 1;

        match guess.cmp(&secret_number) {
            std::cmp::Ordering::Less => {
                println!("Too low!");
            }

            std::cmp::Ordering::Greater => {
                println!("Too high!");
            }

            std::cmp::Ordering::Equal => {
                println!("\nCorrect!");
                println!("You won!");
                println!("Total attempts: {}", attempts);
                break;
            }
        }
    }

    Ok(())
}