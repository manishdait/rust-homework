use std::{env, error::Error, fs};

pub struct Config {
    pub filename: String,
    pub query: String,
    pub case_sensitive: bool,
}

impl Config {
    pub fn new(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(String::from("Invalid number of command line args"));
        }

        let case_sensitive = env::var("CASE_INSENSITIVE").is_err();

        let filename = args[1].clone();
        let query = args[2].clone();
        Ok(Config { filename, query, case_sensitive })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(config.filename)?;

    let result = if config.case_sensitive {
        search(&config.query, &content)
    } else {
        search_case_insensitive(&config.query, &content)
    };
    
    for line in result {
        println!("{}", line)
    }
    Ok(())
}

fn search<'a>(query: &'a str, contents: &'a str) -> Vec<&'a str> {
    let mut result: Vec<&str> = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            result.push(line);
        }
    }

    return result;
}

fn search_case_insensitive<'a>(query: &'a str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut result: Vec<&str> = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            result.push(line);
        }
    }

    return result;
}



#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn one_resut() {
        let query = "duct";
        let contnet = "\
Rust,
safe, fast, productive
Pick three,
Duct tape
        ";

        assert_eq!(vec!["safe, fast, productive"], search(query, contnet));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contnet = "\
Rust,
safe, fast, productive
Pick three,
Trust me
        ";

        assert_eq!(vec!["Rust,", "Trust me"], search_case_insensitive(query, contnet));
    } 
}
