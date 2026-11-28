use std::{fs::File, io::{self, ErrorKind, Read}};

fn main() {
    // panic!("Unrecovrable...");

    /*
    enum Result<T, E> {
        Ok(T),
        Err(E),
    }
    */

    // let file = File::open("test.txt");
    // let file = match file {
    //     Ok(f) => f,
    //     Err(e) => match e.kind() {
    //         ErrorKind::NotFound => match File::create("test.txt") {
    //             Ok(fc) => fc,
    //             Err(e) => panic!("Problem creating file: {:?}", e),
    //         },
    //         other_err => panic!("Problem opening file: {:?}", other_err),
    //     },
    // };

    let file = File::open("test.txt").unwrap_or_else(| error | {
        if error.kind() == ErrorKind::NotFound {
            File::create("test.txt").unwrap_or_else(| errror | {
                panic!("Problem creating file: {:?}", error);
            })
        } else {
            panic!("Problem opening file: {:?}", error);
        }
    });
}

fn read_file(filename: String) -> Result<String, io::Error> {
    // let mut file = File::open(filename)?;

    // let mut file = match File::open(filename) {
    //     Ok(f) => f,
    //     Err(e) => return  Err(e)
    // };

    let mut content = String::new();
    // match file.read_to_string(&mut content) {
    //     Ok(_) => Ok(content),
    //     Err(e) => Err(e)
    // }

    // file.read_to_string(&mut content)?;
    File::open(filename)?.read_to_string(&mut content)?;
    Ok(content)
}
