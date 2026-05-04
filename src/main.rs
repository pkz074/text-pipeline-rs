use std::env;
use std::io::{self, BufRead};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let transforms = match parse_args(args) {
        Ok(transforms) => transforms,
        Err(error) => {
            eprintln!("Error: {}", error);
            return;
        }
    };

    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        match line {
            Ok(input) => {
                let output = apply_all(input, &transforms);
                println!("{}", output);
            }
            Err(error) => {
                eprintln!("Error reading stdin: {}", error);
            }
        }
    }
}

impl Transform for Trim {
    fn apply(&self, input: String) -> String {
        input.trim().to_string()
    }
}

impl Transform for Upper {
    fn apply(&self, input: String) -> String {
        input.to_uppercase()
    }
}
impl Transform for Lower {
    fn apply(&self, input: String) -> String {
        input.to_lowercase()
    }
}

impl Transform for Prefix {
    fn apply(&self, input: String) -> String {
        format!("{}{}", self.value, input)
    }
}

impl Transform for Suffix {
    fn apply(&self, input: String) -> String {
        format!("{}{}", input, self.value)
    }
}

impl Transform for Replace {
    fn apply(&self, input: String) -> String {
        input.replace(&self.from, &self.to)
    }
}
fn apply_all(input: String, transforms: &[Box<dyn Transform>]) -> String {
    let mut current = input;
    for transform in transforms {
        current = transform.apply(current);
    }
    current
}

struct Trim;
struct Upper;
struct Lower;
struct Prefix {
    value: String,
}
struct Suffix {
    value: String,
}
struct Replace {
    from: String,
    to: String,
}
trait Transform {
    fn apply(&self, input: String) -> String;
}

fn parse_args(args: Vec<String>) -> Result<Vec<Box<dyn Transform>>, String> {
    let mut transforms: Vec<Box<dyn Transform>> = Vec::new();

    for arg in args {
        let transform = parse_transform(&arg)?;
        transforms.push(transform);
    }

    Ok(transforms)
}

fn parse_transform(arg: &str) -> Result<Box<dyn Transform>, String> {
    if arg == "trim" {
        Ok(Box::new(Trim))
    } else if arg == "upper" {
        Ok(Box::new(Upper))
    } else if arg == "lower" {
        Ok(Box::new(Lower))
    } else if let Some(value) = arg.strip_prefix("prefix:") {
        Ok(Box::new(Prefix {
            value: value.to_string(),
        }))
    } else if let Some(value) = arg.strip_prefix("suffix:") {
        Ok(Box::new(Suffix {
            value: value.to_string(),
        }))
    } else if let Some(rest) = arg.strip_prefix("replace:") {
        let parts: Vec<&str> = rest.split(':').collect();

        if parts.len() != 2 {
            return Err(format!(
                "Invalid replace command '{}'. Use replace:from:to",
                arg
            ));
        }

        Ok(Box::new(Replace {
            from: parts[0].to_string(),
            to: parts[1].to_string(),
        }))
    } else {
        Err(format!("Unknown transform '{}'", arg))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn trim_remove_whitespace_test() {
        let transform = Trim;
        assert_eq!(transform.apply("    hello    ".to_string()), "hello");
    }

    #[test]
    fn upper_case_test() {
        let transform = Upper;
        assert_eq!(transform.apply("hello".to_string()), "HELLO");
    }
    #[test]
    fn lower_case_test() {
        let transform = Lower;
        assert_eq!(transform.apply("HELLO".to_string()), "hello");
    }

    #[test]
    fn prefix_input_test() {
        let transform = Prefix {
            value: "TODO: ".to_string(),
        };

        assert_eq!(
            transform.apply("finish resume".to_string()),
            "TODO: finish resume"
        );
    }

    #[test]
    fn suffix_test() {
        let transform = Suffix {
            value: "!".to_string(),
        };

        assert_eq!(transform.apply("hello".to_string()), "hello!");
    }

    #[test]
    fn replace_test() {
        let transform = Replace {
            from: "hello".to_string(),
            to: "hi".to_string(),
        };

        assert_eq!(transform.apply("hello world".to_string()), "hi world");
    }

    #[test]
    fn parse_trim() {
        let result = parse_transform("trim").unwrap();
        assert_eq!(result.apply("  hi  ".to_string()), "hi");
    }

    #[test]
    fn invalid_command() {
        let result = parse_transform("banana");
        assert!(result.is_err());
    }
}
