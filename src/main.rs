use std::io;
fn main() {
    loop {
        println!("--- Enter an Integer to find its Fibonacci sequence ---");
        let user_input: i32 = match read_input().trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid choice! Please enter a valid Integer");
                continue;
            }
        };
        let x: Vec<i32> = fibonacci_sequence(user_input);
        println!("{:?}", x);
        break;
    }
}

fn fibonacci_generator(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    } else if n == 1 {
        return 1;
    }
    fibonacci_generator(n - 1) + fibonacci_generator(n - 2)
}

fn fibonacci_sequence(n: i32) -> Vec<i32> {
    let mut numbers: Vec<i32> = Vec::new();

    for i in 0..n {
        numbers.push(fibonacci_generator(i));
    }
    numbers
    
}

/// Reads a line from stdin (reusable input function)
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input.");
    input
}
