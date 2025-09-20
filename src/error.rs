#[derive(Debug)]
pub enum MyError {
    ParseError(String),
    InvalidChoice,
}

impl std::fmt::Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MyError::ParseError(e) => write!(f, "Input is not a valid number: {}", e),
            MyError::InvalidChoice => {
                write!(f, "Invalid choice. Please enter a number from 1 to 3.")
            }
        }
    }
}

impl From<std::num::ParseFloatError> for MyError {
    fn from(e: std::num::ParseFloatError) -> Self {
        MyError::ParseError(e.to_string())
    }
}

impl From<std::num::ParseIntError> for MyError {
    fn from(e: std::num::ParseIntError) -> Self {
        MyError::ParseError(e.to_string())
    }
}
