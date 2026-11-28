// use std::io::*;

// by default every child thing is private
mod front_of_house;

fn serve_order() {
    println!("Serving order...");
}

mod back_of_house {
    fn fix_incorrect_order() {
        cook_order();
        super::serve_order(); // super ref parent module
    }

    fn cook_order() {}

    #[derive(Debug)]
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String, // private field
    }

    impl Breakfast {
        pub fn summer(toast: String) -> Breakfast {
            Breakfast {
                toast,
                seasonal_fruit: String::from("Mango"),
            }
        }
    }

    #[derive(Debug)]
    pub enum Apitizer {
        Soup,
        Salad,
    }
}

pub use crate::front_of_house::hosting; // absolute
// use self::front_of_house::hosting; // relative

pub fn eat_at_restaurent() {
    // absolute path
    // crate::front_of_house::hosting::add_to_waitlist();

    // relative path
    // front_of_house::hosting::add_to_waitlist();

    hosting::add_to_waitlist();
}

fn eat_breakfast() {
    let mut food = back_of_house::Breakfast::summer(String::from("rye"));
    println!("{:?}", food);

    food.toast = String::from("wheat");
    print!("{:?}", food);

    let apitizer = back_of_house::Apitizer::Salad;
    println!("{:?}", apitizer);
}
