use std::{fmt::Display, iter::Sum};

struct NewsArticle {
    author: String,
    headline: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{} by {}", self.headline, self.author)
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{} by {}", self.content, self.username)
    }
}

struct Blog {
    user: String,
    text: String,
}

impl Summary for Blog {}

trait Summary {
    // fn summarize(&self) -> String;

    // default -> can access method in here
    fn summarize(&self) -> String {
        format!("Not implemented...")
    }
}

fn main() {
    let article = NewsArticle {
        author: String::from("Bob"),
        headline: String::from("World is ending..."),
    };
    let tweet = Tweet {
        username: String::from("Jhon"),
        content: String::from("Crypto is dead"),
    };
    let blog = Blog {
        user: String::from("Tim"),
        text: String::from("Blog content"),
    };

    println!("News article: {}", article.summarize());
    println!("Tweet: {}", tweet.summarize());
    println!("Blog: {}", blog.summarize());

    notify(&tweet);
    notify(&article);
    notify(&blog);
}

// somthing that implement Summary

fn notify(item: &impl Summary) {
    println!("Summary: {}", item.summarize());
}

// fn notify(item1: &impl Summary, item2: &impl Summary) {
//     print!("");
// }

// fn notify<T: Summary>(item: &T) {
//     println!("Summary: {}", item.summarize());
// }

// fn notify(item: &(impl Summary + Display)) {
//     println!("Summary: {}", item.summarize());
// }

// fn some_thing<T: Clone + PartialOrd, U: PartialEq>(a: &T, b: &U) {
//     //...
// }

fn some_thing<T, U>(a: &T, b: &U)
where
    T: Clone + PartialOrd,
    U: PartialEq,
{
    //...
}
