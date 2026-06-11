use std::{
    error::Error,
    io::{self, Write},
    process::exit,
};

/// Reads a space-separated list of integers from standard input.
///
/// # Arguments
/// * `prompt` - Message displayed to the user before input.
///
/// # Returns
/// * `Ok(Vec<i32>)` containing the parsed integers.
/// * `Err(...)` if input reading or integer parsing fails.
/// # Note
/// * Uses the `?` operator for error propagation.
///  If an operation fails,
///  the error is automatically returned to the caller.
fn get_int_list(prompt: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    let mut input = String::new();

    // Display the prompt
    print!("{}", prompt);

    // Flush stdout so the prompt appears immediately.
    // Without this, the prompt may remain in the output buffer
    // until after the user enters input.
    io::stdout().flush()?;

    // Read a full line from stdin
    io::stdin().read_line(&mut input)?;

    // Split the input into whitespace-separated tokens,
    // parse each token as i32, and collect them into a Vec<i32>.
    //
    // Example:
    // Input: "5 2 8 1"
    // Output: vec![5, 2, 8, 1]
    //
    // If any token fails to parse, the error is propagated.
    Ok(input
        .split_whitespace()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?)
}

/// Sorts a vector of integers using the Bubble Sort algorithm.
///
/// Bubble Sort repeatedly compares adjacent elements and swaps
/// them if they are in the wrong order.
///
/// Time Complexity:
/// - Best Case: O(n)   (already sorted)
/// - Average Case: O(n²)
/// - Worst Case: O(n²)
///
/// Space Complexity:
/// - O(1) (in-place sorting)
fn bubble_sort(arr: &mut Vec<i32>) {
    let n = arr.len();

    // Outer loop controls the number of passes.
    // After each pass, the largest unsorted element
    // is placed at its correct position.
    for i in 0..n {
        let mut swapped = false;

        // Compare adjacent elements and swap if necessary.
        // The last i elements are already sorted,
        // so we don't need to check them again.
        for j in 0..(n - i - 1) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }

        // Optimization:
        // If no swaps occurred during a pass,
        // the array is already sorted.
        if !swapped {
            break;
        }
    }
}

fn main() {
    // Read the list of integers from the user.
    let mut numbers = match get_int_list("Enter a list of numbers (space-separated): ") {
        Ok(numbers) => numbers,

        // Handle invalid input gracefully.
        Err(err) => {
            eprintln!("Invalid input: {}", err);
            exit(0);
        }
    };

    // Display the original array before sorting.
    println!("Original array: {:?}", numbers);

    // Sort the array in-place.
    bubble_sort(&mut numbers);

    // Display the sorted array.
    println!("Sorted array: {:?}", numbers);
}
