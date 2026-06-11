use std::collections::HashSet;
use std::error::Error;
use std::io::{self, Write};
use std::process::exit;

/// Represents a node in the tree.
///
/// Each node stores:
/// - its unique ID
/// - its parent's ID (-1 means no parent/root)
/// - a set of its children's IDs
#[derive(Debug)]
struct Node {
    id: i8,
    parent: i8,
    children: HashSet<i8>,
}

impl Node {
    /// Creates a new node with the given ID.
    ///
    /// By default:
    /// - parent is set to -1 (no parent)
    /// - children set is empty
    fn new(id: i8) -> Self {
        Self {
            id,
            parent: -1,
            children: HashSet::new(),
        }
    }

    /// Assigns a parent to this node.
    fn set_parent(&mut self, parent: i8) {
        self.parent = parent;
    }

    /// Adds a child node ID to this node's children set.
    ///
    /// HashSet automatically prevents duplicate children.
    fn add_child(&mut self, child: i8) {
        self.children.insert(child);
    }
}

/// Reads a single integer from standard input.
///
/// # Arguments
/// * `prompt` - Text displayed before waiting for user input.
///
/// # Returns
/// * `Ok(i8)` if parsing succeeds.
/// * `Err(...)` if input reading or parsing fails.
/// # Note
/// * Uses the `?` operator for error propagation.
///  If an operation fails,
///  the error is automatically returned to the caller.
fn get_int(prompt: &str) -> Result<i8, Box<dyn Error>> {
    let mut input = String::new();

    // Display prompt
    print!("{}", prompt);

    // Flush stdout so the prompt appears immediately.
    io::stdout().flush()?;

    // Read input from the user.
    io::stdin().read_line(&mut input)?;

    // Remove leading/trailing whitespace and parse as i8.
    Ok(input.trim().parse()?)
}

fn main() {
    // Read the number of nodes from the user.
    let n_nodes = match get_int("Enter the number of nodes: ") {
        Ok(val) => val,
        Err(err) => {
            eprintln!("Invalid input: {}", err);
            exit(0);
        }
    };

    // Create an empty tree represented as a vector of nodes.
    let mut tree: Vec<Node> = Vec::new();

    // Initialize all nodes.
    //
    // Example:
    // If n_nodes = 4, create nodes:
    // 0, 1, 2, 3
    for i in 0..n_nodes {
        tree.push(Node::new(i));
    }

    println!("Now enter the parent of each node, -1 means node has no parent, ie. the root");

    // Tracks whether a root node has already been assigned.
    //
    // A valid tree must have exactly one root.
    let mut is_root_set = false;

    // Ask for the parent of each node.
    for i in 0..n_nodes {
        let parent_id = match get_int(&format!("{}: ", i)) {
            Ok(val) => val,
            Err(err) => {
                eprintln!("Invalid input: {}", err);
                exit(0);
            }
        };

        // Parent ID of -1 indicates that this node is the root.
        if parent_id == -1 {
            // Ensure only one root exists.
            if is_root_set {
                eprintln!("Error: multiple roots detected. Only one parent can be the root.");
                exit(0);
            }

            is_root_set = true;
        }
        // Validate parent ID range.
        else if parent_id < 0 || parent_id >= n_nodes {
            eprintln!("Error: parent ID must be between -1 and {}.", n_nodes - 1);
            exit(0);
        }
        // Establish parent-child relationship.
        else {
            // Set node i's parent.
            tree[i as usize].set_parent(parent_id);

            // Add node i as a child of parent_id.
            tree[parent_id as usize].add_child(i);
        }
    }

    // Display the constructed tree.
    println!("\nTree structure:");

    for node in &tree {
        // Root node has no parent.
        if node.parent == -1 {
            print!("Node {} (Root):    ", node.id);
        } else {
            print!("Node {}: Parent: {} ", node.id, node.parent);
        }

        // Display all children of the node.
        println!("Children: {:?}", node.children);
    }
}
