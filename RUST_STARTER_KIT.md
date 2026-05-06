# The Rust Syntax Cheatsheet

Variables & Mutability
By default, variables in Rust are immutable (cannot be changed). You must explicitly opt-in to mutability.

```Rust
let x = 5;       // Immutable variable
// x = 6;        // ERROR: cannot assign twice to immutable variable

let mut y = 10;  // Mutable variable
y = 20;          // OK

// Shadowing: Re-declaring a variable (often used to change its type)
let z = "123";
let z: i32 = z.parse().unwrap(); 
```

Functions
Notice that the return value does not need a return keyword or a semicolon if it's the last expression in the block.

```Rust
fn add(a: i32, b: i32) -> i32 {
    a + b // No semicolon means this value is returned
}
```

Control Flow

```Rust
// If / Else (can be used as an expression)
let condition = true;
let number = if condition { 5 } else { 6 };

// Loops
loop { break; }           // Infinite loop, must use break
while number < 10 { ... } // Standard while
for i in 0..5 { ... }     // Iterates 0, 1, 2, 3, 4
```

Match (The Switch Statement on Steroids)
match is exhaustive; you must handle every possible case.

```Rust
let status = 200;
match status {
    200 => println!("OK"),
    404 => println!("Not Found"),
    _ => println!("Some other error"), // _ is the default/catch-all
}
```

Ownership & Borrowing (The Core of Rust)
This is what makes Rust unique.

Each value has a variable called its owner.

There can only be one owner at a time.

When the owner goes out of scope, the value is dropped (memory is freed).

```Rust
// Move (Ownership transferred)
let s1 = String::from("hello");
let s2 = s1; 
// println!("{}", s1); // ERROR: value borrowed here after move

// Borrowing (Passing a reference)
let s3 = String::from("world");
let len = calculate_length(&s3); // Pass an immutable reference
println!("{}, length: {}", s3, len); // s3 is still valid

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

Enums & Error Handling
Rust doesn't use null or try/catch exceptions. It uses Enums.

```Rust
// Option: Used when a value might be absent
enum Option<T> {
    Some(T),
    None,
}

// Result: Used for operations that can fail
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// Example usage
let result: Result<i32, &str> = Ok(200);
match result {
    Ok(val) => println!("Success: {}", val),
    Err(e) => println!("Error: {}", e),
}
```

# Common Compile Errors (And How to Fix Them)

Rust's compiler errors are incredibly descriptive. Always read the message it outputs!

E0382: use of moved value

Why it happens: You tried to use a variable (like a String or Vec) after you assigned it to another variable or passed it to a function without a reference.

The Fix: Pass a reference (&var) to the function instead, or .clone() the value if you genuinely need two independent copies (though cloning uses more memory).

E0596: cannot borrow as mutable

Why it happens: You are trying to change data through an immutable reference (&T) or a variable not declared with mut.

The Fix: Change let to let mut, or change &T to &mut T.

E0499: cannot borrow as mutable more than once at a time

Why it happens: Rust prevents "data races" by ensuring you can only have one active mutable reference to a piece of data at any given time in a specific scope.

The Fix: Restructure your code so the first mutable reference goes out of scope before creating the second one.

E0502: cannot borrow as mutable because it is also borrowed as immutable

Why it happens: You cannot read data (&) while someone else has the power to change it (&mut).

The Fix: Drop the immutable reference before taking the mutable one.

# Where to Practice Rust

1. Rustlings (Highly Recommended for Beginners)

What it is: A series of small exercises designed by the official Rust team.

How it works: It intentionally gives you code with compile errors. Your job is to fix the errors to make the code compile. It holds your hand through syntax, variables, ownership, and concurrency.

Where to find it: Search for "Rustlings GitHub". You install it locally, and it runs in your terminal.

2. The Rust Playground

What it is: An official, browser-based Rust environment.

How it works: You can write, compile, and run Rust code entirely in your browser without installing anything. It's perfect for testing small snippets, like the Arc and Mutex examples you need for your quiz.

Where to find it: play.rust-lang.org

3. Exercism (Rust Track)

What it is: A platform with coding challenges ranging from easy to very hard.

How it works: You download the exercise, solve it locally, submit it, and you can even request free mentoring from experienced Rust developers on your solutions.

Where to find it: exercism.org/tracks/rust