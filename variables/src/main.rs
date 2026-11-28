use std::{iter, range};

fn main() {
    const COUNT: u32 = 10_000; // not mutable/type-anotated

    let x = 10;
    println!("inmutable: {}", x);

    // shadowing x
    let mut x = 10;
    println!("mutable: {}", x);
    x = 1;
    println!("mutable {}", x);

    // Scalar datatypes (represent a single value)
    let a: i32 = 10;
    let b: i32 = 0b101;
    let c: i32 = 0xfff;
    let d: i32 = 0o10;
    let e: u8 = b'a';

    let f = 1.2;
    let g: f32 = 0.2;

    let h: bool = true;
    let i: bool = false;

    let j: char = 'A';

    // Compound datatype
    let tup: (&str, u32) = ("Spongebob", 12);

    // destructuring
    let (name, age) = tup;
    println!("(name: {}, age: {})", name, age);

    // point
    let name = tup.0;
    let age = tup.1;
    println!("(name: {}, age: {})", name, age);

    let arr: [i32; 4] = [1, 2, 3, 4];
    println!("arr: {:?}", arr);

    let empty_arr = [0; 4];
    println!("arr: {:?}", empty_arr);

    // Functions
    do_something();
    let result = fibo(7);
    println!("Result fibo(7): {}", result);

    // Conditions
    let a = 10;
    if a > 10 {
        println!("A is greater than 10");
    } else if a < 10 {
        println!("A is less than 10");
    } else {
        println!("A is equal to 10");
    }

    let condition = true;
    let value = if condition { -10 } else { 10 };
    println!("{}", value);

    // Loop
    let mut i = 0;
    loop {
        println!("Inside loop i: {}", i);
        i += 1;
        if i >= 10 {
            break;
        }
    }

    i = 0;
    while (i < 10) {
        println!("Inside while i: {}", i);
        i += 1;
    }

    for i in 0..10 {
        println!("For Loop: {}", i);
    }

    let arr = [10, 20, 30, 40];
    for i in arr {
        println!("{}", i);
    }

    for i in arr.iter() {
        println!("{}", i);
    }

    // Comments
    
    /*
      Block Comments
    */
}

fn do_something() {
    println!("Calling do_something()...");
}

fn fibo(n: i32) -> i32 {
    if n < 2 {
        return n;
    }

    fibo(n - 1) + fibo(n - 2)
}
