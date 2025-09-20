use crate::error;
use crate::utilities;

pub fn menu() -> Result<(), error::MyError> {
    loop {
        let list = vec!["Celsius", "Kelvin", "Back"];
        utilities::menu_builder("Celsius", list);

        let choice = utilities::read_and_parse::<i8>();

        match choice {
            Ok(c) => match c {
                1 => to_celsius(),
                2 => to_kelvin(),
                3 => break Ok(()),
                _ => return Err(error::MyError::InvalidChoice),
            },
            Err(_) => println!("Invalid choice. Please enter a number."),
        }
    }
}

fn to_celsius() {
    println!("Input temperature in Fahrenheit: ");
    match utilities::read_and_parse::<f64>() {
        Ok(fahrenheit) => {
            let celsius = (5.0 / 9.0) * (fahrenheit - 32.0);
            println!("{} °F is {} °C", fahrenheit, celsius);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}

fn to_kelvin() {
    println!("Input temperature in Fahrenheit: ");
    match utilities::read_and_parse::<f64>() {
        Ok(fahrenheit) => {
            let kelvin = (5.0 / 9.0) * (fahrenheit - 32.0) + 273.15;
            println!("{} °F is {} K", fahrenheit, kelvin);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}
