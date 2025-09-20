pub fn menu_builder(name: &str, list: Vec<&str>) {
    println!("=== {} Conversion ===", name);
    for (index, item) in list.into_iter().enumerate() {
        println!("{}. {}", index + 1, item);
    }
    println!("Choose one: ")
}

pub fn read_and_parse<T: std::str::FromStr>() -> Result<T, Box<dyn std::error::Error>>
where
    T::Err: std::error::Error + 'static,
{
    let mut input_str = String::new();
    std::io::stdin().read_line(&mut input_str)?;

    Ok(input_str.trim().parse()?)
}
