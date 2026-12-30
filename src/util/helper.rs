use std::io;

pub fn read_value<T>(
    prompt: &str,
    error: &str,
    mut parse: impl FnMut(&str) -> Option<T>,
) -> Option<T> {
    let mut input = String::new();

    loop {
        input.clear();
        println!("{prompt}");

        match io::stdin().read_line(&mut input) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }

        if let Some(value) = parse(input.trim()) {
            return Some(value);
        }

        println!("{error}");
    }
}
