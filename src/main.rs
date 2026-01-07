fn main() {
    let numbers = fizz_buzz(100, 3, 5, "Fizz", "Buzz");
    println!("{:?}", numbers);
}

/// The fizz_buzz functions that allows the mod and expression to be dynamic
fn fizz_buzz(n: u32, mod1: u32, mod2: u32, expression1: &str, expression2: &str) -> Vec<String> {
    // I used .map cos iterators are better for transformation than for loop
    (1..=n)
        .map(|num| {
            let mut output = String::new();
            // I used push_str and not format! because format creates a new string
            if num % mod1 == 0 { output.push_str(expression1); } 
            if num % mod2 == 0 { output.push_str(expression2); }
            // I used .is_empty rather than == "" to make the code more idiomatic
            if output.is_empty() { output = num.to_string(); }
            output
        })
        .collect()
}