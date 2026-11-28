#[derive(Debug)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    is_active: bool,
}

impl User {
    fn deactivate_user(&mut self) {
        self.is_active = false;
    }

    fn to_string(&self) -> String {
        format!("User({}, {}, {}, {})", self.username, self.email, self.sign_in_count, self.is_active)
    }

    fn get_username(&self) -> String {
        return self.username.clone();
    }
}

impl User {
    fn new(username: String, email: String) -> User {
        User {
            username,
            email,
            sign_in_count: 0,
            is_active: true,
        }
    }

    fn equals(&self, other: &User) -> bool {
        return self.username == other.username && self.email == other.email;
    }
}

// Tuple Struct
struct Color(i32, i32, i32);

#[derive(Debug)]
struct Point(i32, i32, i32);

fn main() {
    let bob = User {
        username: String::from("Bob"),
        email: String::from("bob@dev.in"),
        sign_in_count: 0,
        is_active: true,
    };
    println!("{} -> {:?}", bob.username, bob);

    let mut tim = User {
        username: String::from("Tim"),
        email: String::from("tim@dev.in"),
        sign_in_count: 0,
        is_active: true,
    };
    println!("{}", tim.username);

    tim.username = String::from("Timmy");
    println!("{}", tim.username);

    let kate = User::new(String::from("Kate"), String::from("kate@dev.in"));
    println!("{:?}", kate);

    let pam = User {
        username: String::from("Pam"),
        email: String::from("pam@dev.in"),
        ..kate
    };
    println!("{:?}", pam);

    let point = Point(1, 2, 3);
    println!("{:?}", point);

    println!("{}", pam.to_string());
}
