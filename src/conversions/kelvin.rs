use crate::error;
use crate::utilities;

pub fn menu() -> Result<(), error::MyError> {
    loop {
        let list = vec!["Celsius", "Fahrenheit", "Back"];
        utilities::menu_builder("Celsius", list);

        let choice = utilities::read_and_parse::<i8>();

        match choice {
            Ok(c) => match c {
                1 => to_celsius(),
                2 => to_fahrenheit(),
                3 => break Ok(()),
                _ => return Err(error::MyError::InvalidChoice),
            },
            Err(_) => println!("Invalid choice. Please enter a number."),
        }
    }
}

fn to_celsius() {
    println!("Input temperature in Kelvin: ");
    match utilities::read_and_parse::<f64>() {
        Ok(kelvin) => {
            let celsius = kelvin - 273.15;
            println!("{} K is {} °C", kelvin, celsius);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}

fn to_fahrenheit() {
    println!("Input temperature in Kelvin: ");
    match utilities::read_and_parse::<f64>() {
        Ok(kelvin) => {
            let fahrenheit = (9.0 / 5.0) * (kelvin - 273.15) + 32.0;
            println!("{} K is {} °F", kelvin, fahrenheit);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}
