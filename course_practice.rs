// CHAPTER 1: Write Your First Program
fn hello_world() {
    println!("Hello, World! (Chapter 1)");
}

// CHAPTER 2: Primitive Data Types
fn primitive_types() {
    let integer: i32 = 42;      // Integer
    let float: f64 = 3.14;       // Float
    let boolean: bool = true;    // Boolean
    let character: char = 'R';    // Character
    
    println!("Int: {}, Float: {}, Bool: {}, Char: {}", 
             integer, float, boolean, character);
}

// CHAPTER 3: Compound Data Types
fn compound_types() {
    // Tuples
    let tuple: (i32, f64, char) = (500, 6.4, 'Z');
    println!("Tuple: {:?}", tuple);
    
    // Arrays
    let array = [1, 2, 3, 4, 5];
    println!("Array: {:?}", array);
    
    // Slices
    let slice = &array[0..3];
    println!("Slice: {:?}", slice);
}

// CHAPTER 4: Functions
fn functions_practice() {
    // Function with parameters and return
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    
    // Function returning multiple values via tuple
    fn split_at(s: &str, pos: usize) -> (&str, &str) {
        s.split_at(pos)
    }
    
    println!("Add result: {}", add(10, 5));
    let (first, last) = split_at("Rust Course", 4);
    println!("Split: '{}' and '{}'", first, last);
}

// CHAPTER 5: Program Flow Control
fn flow_control() {
    // if/else
    let number = 7;
    if number < 5 {
        println!("Less than 5");
    } else if number == 7 {
        println!("It's 7!");
    } else {
        println!("Something else");
    }
    
    // loops
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 3 {
            break;
        }
    }
    println!("Loop ran {} times", counter);
    
    // while
    let mut n = 3;
    while n > 0 {
        println!("While: {}", n);
        n -= 1;
    }
    
    // for
    let items = ["Rust", "is", "fun"];
    for item in items.iter() {
        println!("For: {}", item);
    }
}

fn main() {
    println!("=== LinkedIn Learning Rust Course Practice ===\n");
    
    hello_world();
    println!();
    
    primitive_types();
    println!();
    
    compound_types();
    println!();
    
    functions_practice();
    println!();
    
    flow_control();
}