mod roman;

use std::env;
use std::process::ExitCode;
use roman::{parse_roman, to_roman};

fn usage() -> &'static str {
    "usage: roman <value> --to <int|roman>"
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{}", output);
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{}", message);
            eprintln!("{}", usage());
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        return Err(String::from("missing value"));
    }
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return Ok(String::from(usage()));
    }

    let mut value_arg: Option<&str> = None;
    let mut to = String::from("int");
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--to" => {
                index += 1;
                if index >= args.len() {
                    return Err(String::from("--to needs a target"));
                }
                to = args[index].clone();
            }
            "--help" | "-h" => return Ok(String::from(usage())),
            token if token.starts_with("--") => {
                return Err(format!("unknown option: {}", token));
            }
            token => {
                if value_arg.is_some() {
                    return Err(String::from("only one value is accepted"));
                }
                value_arg = Some(token);
            }
        }
        index += 1;
    }

    let value = value_arg.ok_or_else(|| String::from("missing value"))?;
    match to.as_str() {
        "int" => parse_roman(value).map(|number| number.to_string()).map_err(|error| error.to_string()),
        "roman" => {
            let number = value
                .parse::<u32>()
                .map_err(|_| format!("not an integer: {}", value))?;
            to_roman(number).map_err(|error| error.to_string())
        }
        other => Err(format!("unknown target: {}", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_numeral_to_int() {
        assert_eq!(run(&[String::from("MCMXCIV"), String::from("--to"), String::from("int")]), Ok(String::from("1994")));
    }

    #[test]
    fn converts_int_to_numeral() {
        assert_eq!(run(&[String::from("2024"), String::from("--to"), String::from("roman")]), Ok(String::from("MMXXIV")));
    }

    #[test]
    fn rejects_missing_target_value() {
        assert!(run(&[String::from("IV"), String::from("--to")]).is_err());
    }
}
