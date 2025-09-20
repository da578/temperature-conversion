use crate::error;
use crate::utilities;

pub fn menu() -> Result<(), error::MyError> {
    loop {
        let list = vec!["Fahrenheit", "Kelvin", "Back"];
        utilities::menu_builder("Celsius", list);

        let choice = utilities::read_and_parse::<i8>();

        match choice {
            Ok(c) => match c {
                1 => to_fahrenheit(),
                2 => to_kelvin(),
                3 => break Ok(()),
                _ => return Err(error::MyError::InvalidChoice),
            },
            Err(_) => println!("Invalid choice. Please enter a number."),
        }
    }
}

fn to_fahrenheit() {
    println!("Input temperature in Celsius: ");
    match utilities::read_and_parse::<f64>() {
        Ok(celsius) => {
            let fahrenheit = ((9.0 / 5.0) * celsius) + 32.0;
            println!("{} °C is {} °F", celsius, fahrenheit);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}

fn to_kelvin() {
    println!("Input temperature in Celsius: ");
    match utilities::read_and_parse::<f64>() {
        Ok(celsius) => {
            let kelvin = celsius + 273.15;
            println!("{} °C is {} K", celsius, kelvin);
        }
        Err(_) => {
            println!("Invalid input. Please enter a number.");
        }
    }
}
