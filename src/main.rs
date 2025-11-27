use std::io; //import stand io modules for inputs
use rand::Rng; //import Rand module for random secret number to guess

// main function
fn main() {
    //welcome message
    println!("Welcome to Guessy, A game which is harder to beat!");

    // ask the user to input a number message
    println!("Guess a number >");

    // set a secret number for guess
    let secret_number = rand::thread_rng().gen_range(1..=1000);

    //lop for keep asking and entering input
    loop{

        //guess variable for the user's guess
        let mut guess = String::new();

        //read the input
        io::stdin().read_line(&mut guess).expect("Failed to read line, unexpected error! Make a issue along qith your terminal and system details in Github issues of this repo from TheAhumMaitra");

        //shadowing for good guess storing
        let guess: i128 = guess.trim().parse().expect("Please type a number!");
        //if user guessed the number
        if guess == secret_number {
            println!("You gueesed the number right! You gueesed {guess} and the secret number is {secret_number}, which is correct! Congrats after "); //print correct and congrats message
            break; //break the loop
        }

        //user not guessed correctly message
        println!("Sorry, you guess - {guess} is incorrect");
        //continue the loop
   }
}
