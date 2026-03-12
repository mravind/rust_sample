//! A sample Rust program demonstrating basic language features.

use std::env;

/// Greets a name with an optional title.
fn greet(name: &str, title: Option<&str>) -> String {
    match title {
        Some(t) => format!("Hello, {} {}!", t, name),
        None => format!("Hello, {}!", name),
    }
}

/// Computes the nth Fibonacci number (0-indexed).
fn fib(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n - 1) + fib(n - 2),
    }
}

fn main() {
    println!("{}", greet("Rust", Some("world of")));
    println!();

    // Basic types and control flow
    let nums = [1, 2, 3, 4, 5];
    let sum: i32 = nums.iter().sum();
    println!("Sum of {:?} = {}", nums, sum);

    // First few Fibonacci numbers
    println!("Fibonacci: ");
    for i in 0..10 {
        print!("{} ", fib(i));
    }
    println!();

    // Optional: greet the first command-line argument
    if let Some(arg) = env::args().nth(1) {
        println!("\n{}", greet(&arg, None));
    }
}
