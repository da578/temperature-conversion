mod conversions;
mod error;
mod utilities;

use crate::conversions::celsius;
use crate::conversions::fahrenheit;
use crate::conversions::kelvin;

fn main() {
    loop {
        let list = vec!["Celsius", "Fahrenheit", "Kelvin", "Exit"];
        utilities::menu_builder("Temperature", list);

        let choice = utilities::read_and_parse::<i8>();

        match choice {
            Ok(c) => match c {
                1 => {
                    if let Err(e) = celsius::menu() {
                        eprintln!("Error: {}", e);
                    }
                }
                2 => {
                    if let Err(e) = fahrenheit::menu() {
                        eprintln!("Error: {}", e);
                    }
                }
                3 => {
                    if let Err(e) = kelvin::menu() {
                        eprintln!("Error: {}", e);
                    }
                }
                4 => {
                    println!("Thank you.");
                    return;
                }
                _ => println!("Invalid choice. Please enter a number from 1 to 4."),
            },
            Err(_) => println!("Invalid choice. Please enter a number."),
        }
    }
}
