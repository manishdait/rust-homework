use core::num;

#[derive(Debug)]
enum IpKind {
    V4(i32, i32, i32, i32),
    V6,
}

#[derive(Debug)]
enum MessageVarient {
    Quit,
    Point { x: i32, y: i32 },
    Tuple(String, i32),
}

impl MessageVarient {
    fn do_something() {
        println!("Doing some stuff");
    }
}

/*
enum Option<T> {
    Some(T),
    None
}
*/

#[derive(Debug)]
enum UsState {
    Alaska,
    Arizona,
    California,
}

enum Coins {
    Penny,
    Nickle,
    Dime,
    Quater(UsState),
}

fn main() {
    let ip_kind = IpKind::V4(121, 0, 0, 1);
    println!("{:?}", ip_kind);

    let varient = MessageVarient::Quit;
    println!("{:?}", varient);

    MessageVarient::do_something();

    // Optional
    let num = Some(5);
    // let num: Option<i32> = None;
    match num {
        Some(x) => println!("x: {}", x),
        None => println!("None"),
    };

    let num = Some(10);
    // let num: Option<i32> = None;
    println!("num: {}", num.unwrap_or(0));

    value_in_cents(Coins::Quater(UsState::Arizona));
    println!("{:?}", plus_one(Some(4)));
    println!("{:?}", plus_one(None));

    // If Let
    let some_val = Some(3);
    match some_val {
        Some(3) => println!("found 3"),
        _ => (),
    }

    if let Some(3) = some_val {
        println!("found 3");
    }
}

fn value_in_cents(coin: Coins) -> u8 {
    match coin {
        Coins::Penny => 1,
        Coins::Nickle => 5,
        Coins::Dime => 10,
        Coins::Quater(state) => {
            println!("State: {:?}", state);
            25
        }
    }
}

fn plus_one(option: Option<i32>) -> Option<i32> {
    match option {
        Some(x) => Some(x + 1),
        _ => None,
    }
}
