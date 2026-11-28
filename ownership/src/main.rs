/*
-------- Ownership Rules --------

1. Each value in rust has varaible, that is called its owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be drop.
*/

fn main() {
    {
        // s is not valid here, since it is not declare
        let s = String::from("hello"); // s comes to life from this point.
        println!("s: {}", s) // can do stuff with s
    } // s is no longer valid, since the scope for s get over

    let x = 5;
    let y = x; // Copy Value

    let s1 = String::from("Hello");
    // let s2 = s1.clone();

    let s2 = s1; // Move (not shallow copy)

    // println!("s1: {}", s1); // s1 no longer valid, after this point.
    println!("s2: {}", s2);

    // Take ownership
    let n = 32;
    makes_copy(n);
    println!("n: {}", n);

    let s = String::from("Hello");
    take_ownership(s);
    // println!("{}", s); // s no longer valid after this point.

    // Give ownership
    let s = gives_ownership();
    println!("s: {}", s);

    // Take and Give Back
    let s1 = String::from("Hello");
    let s1 = takes_and_give_back(s1);

    println!("s1: {}", s1);

    /*
    ------------- References -------------

    1. At given type we can have one mutable refernce or mutiple immutale refrence at any given time
    2. Refrence must be valid, not dangling
    */

    let s = String::from("Hello World");
    // let (length, s) = calculate_length(s);

    let length = calculate_length(&s);
    println!("s: {}, len: {}", length, s);

    let mut word = String::from("hello");
    println!("word: {}", word);
    change(&mut word);
    println!("word: {}", word);

    let mut a = String::from("hello");
    let r1 = &a;
    let r2 = &a;
    // let r3 = &mut a // not allow her
    println!("r1: {}, r2: {}", r1, r2);

    // r1, r2 out of scope
    let r3 = &mut a;
    println!("r3: {}", r3);

    // Slice
    let s = String::from("Hello World");
    println!("first word: {}", first_word(&s));
}

fn makes_copy(n: i32) {
    // n is copy
    println!("n: {}", n);
}

fn take_ownership(s: String) {
    println!("s: {}", s);
}

fn gives_ownership() -> String {
    let string = String::from("Value");
    string
}

fn takes_and_give_back(s: String) -> String {
    s
}

// fn calculate_length(s: String) -> (usize, String) {
//     let len = s.len();
//     (len, s)
// }

fn calculate_length(s: &String) -> usize {
    // Borrowing value
    s.len()
}

fn change(s: &mut String) {
    s.push_str("world");
}

// fn first_word(str: &String) -> usize {
//     let bytes = str.as_bytes();
//     for (indx, &value) in bytes.iter().enumerate() {
//         if value == b' ' {
//             return indx;
//         }
//     }

//     return str.len();
// }

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (indx, &value) in bytes.iter().enumerate() {
        if value == b' ' {
            return &s[..indx];
        }
    }

    return &s[..];
}
