use std::{collections::HashMap, hash::Hash};
use unicode_segmentation::UnicodeSegmentation;

enum DataTypes {
    Int(i32),
    Text(String),
    Boolean(bool),
}

fn main() {
    /*
    ----------- Vector -----------
    */
    let mut v: Vec<i32> = Vec::new();
    println!("{:?}", v);
    v.push(1);
    println!("{:?}", v);

    let mut v1 = vec![1, 2, 3];
    println!("{:?}", v1);
    println!("index 1: {}", &v1[1]);

    match v1.get(3) {
        Some(x) => println!("{}", x),
        None => println!("No element present"),
    };

    for i in &mut v1 {
        *i *= 50;
    }

    for i in &v1 {
        println!("v! {}", i);
    }

    let v: Vec<DataTypes> = vec![DataTypes::Int(32), DataTypes::Boolean(true)];
    for i in &v {
        match i {
            DataTypes::Int(x) => println!("Integer type value: {}", x),
            _ => println!("Not a integer type"),
        }
    }

    /*
    ----------- String -----------
    Stor as collection of UTF-8 encoded bytes
    */
    let s1 = String::new();
    let s2 = "hello";
    let s3 = s2.to_string();
    let s4 = String::from("hello");

    let mut s = String::from("foo");
    s.push_str(" world ");
    s.push('!');
    println!("{}", s);

    let s1 = String::from("foo");
    let s2 = String::from("bar");
    // let s3 = s1 + &s2;

    let s3 = format!("{}{}", s1, s2);
    println!("s3: {}", s3);

    let s = String::from("नमस्ते");
    println!("{}", s.len()); // 18

    // bytes
    for b in s.as_bytes() {
        println!("b!: {}", b);
    }

    // scalar values
    for b in s.chars() {
        println!("c!: {}", b);
    }

    // grapheme cluster
    for b in s.graphemes(true) {
        println!("g!: {}", b);
    }

    /*
    ----------- HashMap -----------
    */
    let blue = String::from("blue");
    let red = String::from("red");

    let mut map: HashMap<String, i32> = HashMap::new();
    map.insert(blue, 10);
    map.insert(red, 3);
    println!("{:?}", map);

    let score = map.get(&String::from("blue"));

    for (key, value) in map {
        println!("{}:{}", key, value);
    }

    let mut count: HashMap<String, i32> = HashMap::new();
    let text = "hello world wonderful world";
    for word in text.split_whitespace() {
        let mut i = count.entry(word.to_string()).or_insert(0);
        *i += 1;
    }

    println!("{:?}", count);
}
