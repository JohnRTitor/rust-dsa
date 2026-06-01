use std::io::{self, Write};

fn get_int(prompt: &str) -> i32 {
    let mut input = String::new();

    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush stdout.");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input.");

    input.trim().parse().expect("Invalid integer")
}

fn bubble_sort(arr: &mut Vec<i32>) {
    let n = arr.len();

    for i in 0..n {
        let mut swapped = false;
        for j in 0..(n - i - 1) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }

        if !swapped {
            break;
        }
    }
}

fn main() {
    let n = get_int("Enter the number of elements: ");

    let mut numbers: Vec<i32> = Vec::new();

    println!("Enter {} integers, line by line: ", n);
    for _ in 0..n {
        numbers.push(get_int(""));
    }

    println!("Original array: {:?}", numbers);
    bubble_sort(&mut numbers);

    println!("Sorted array: {:?}", numbers)
}
