#![allow(dead_code, unused_variables)]
use std::{
    io::{self, Write},
    thread,
    time::Duration,
};

use colored::Colorize;

const COLOR_MAP: [&str; 7] = ["blue", "red", "green", "yellow", "pink", "white", "orange"];

const NO_NONSENSE: bool = false; // Just run the algorithm and print the results, no intermediate
// printing and/or sleeping

fn validate(colorings: Vec<u8>) -> bool {
    if !NO_NONSENSE {
        print_intermediate(&colorings);
    }
    for i in 0..colorings.len() - 1 {
        for j in i..colorings.len() - 1 - i {
            if colorings[i] == colorings[j] && colorings[j] == colorings[i + j + 1] {
                return false;
            }
        }
    }
    true
}

fn attempt_coloring(length: usize, colors: u8) -> Option<Vec<u8>> {
    let mut index = 0;
    let mut current = vec![0; length];
    loop {
        if !NO_NONSENSE {
            thread::sleep(Duration::from_millis(50));
        }
        if index == length {
            return Some(current);
        }

        if validate(current[0..=index].to_vec()) {
            index += 1;
        } else {
            while current[index] == colors - 1 {
                // Maximum color achieved. Must go back
                if index <= 2 {
                    return None;
                }
                current[index] = 0;
                index -= 1;
            }
            current[index] += 1;
        }
    }
}

fn print_result(arr: &[u8]) {
    print!("\r");
    for (ind, col) in arr.iter().enumerate() {
        print!(
            "{}",
            format!(" {}", ind + 1).color(COLOR_MAP[*col as usize])
        );
    }
    println!();
}

fn print_intermediate(arr: &[u8]) {
    print!(
        "\r                                                                                                            "
    );
    print!("\r");
    for (ind, col) in arr.iter().enumerate() {
        print!(
            "{}",
            format!(" {}", ind + 1).color(COLOR_MAP[*col as usize])
        );
    }
    io::stdout().flush().unwrap();
}

fn main() {
    let mut required_colors = 1;
    let mut n = 1;
    loop {
        if let Some(res) = attempt_coloring(n, required_colors) {
            print_result(&res);
            n += 1;
        } else {
            println!("\nS({}) = {}", required_colors, n);
            required_colors += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{attempt_coloring, validate};

    #[test]
    fn validate_simple() {
        assert!(!validate(vec![0, 0]));
        assert!(!validate(vec![0, 0, 0]));
        assert!(!validate(vec![0, 0, 1]));
        assert!(validate(vec![1, 0, 1]));
        assert!(validate(vec![0, 1, 1]));
        assert!(!validate(vec![0, 1, 1, 1]));
    }

    #[test]
    fn attempt_simple() {
        assert!(attempt_coloring(1, 1).is_some());
        assert!(attempt_coloring(2, 1).is_none());
        for i in 1..=4 {
            assert!(attempt_coloring(i, 2).is_some());
        }
        assert!(attempt_coloring(5, 2).is_none());
    }
}
