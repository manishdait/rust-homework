struct Point<T> {
    x: T,
    y: T
}

// struct Point<T, U> {
//     x: T,
//     y: U
// }


impl <T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl <String> Point<String> {
    fn y(&self) -> &String {
        println!("Point can not be string");
        &self.y
    }
}

fn main() {
    let v = vec![1, 2, 3];
    println!("large number: {}", find_max(v));

    let v = vec!['a', 'z', 'b'];
    println!("large char: {}", find_max(v));


    let point = Point{x: 2, y: 2};
    // let point = Point{x: 2, y: 2.3};

    let point = Point{x: "2", y: "5"};
    point.y();
}

// fn find_max(v: Vec<i32>) -> i32 {
//     let mut max = v[0];
//     for i in v {
//         if i > max {
//             max = i;
//         }
//     }
//     return max;
// }

fn find_max<T: PartialOrd + Copy>(v: Vec<T>) -> T {
    let mut max = v[0];
    for i in v {
        if i > max {
            max = i
        }
    }

    max
}