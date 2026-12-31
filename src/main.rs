use std::env;
use std::fs;
use std::process;
use xiplusplus::evaluator::evaluate;
use xiplusplus::lexer::lex;
use xiplusplus::parser::parse;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || args[1] != "run" {
        eprintln!("usage: xpp run <file.xpp>");
        process::exit(1);
    }

    let file = &args[2];
    let source = match fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: {file}:1:1: cannot read file: {error}");
            process::exit(1);
        }
    };

    let tokens = match lex(&source) {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!(
                "error: {file}:{}:{}: {}",
                error.span.line, error.span.column, error.message
            );
            process::exit(1);
        }
    };
    let statements = match parse(&tokens) {
        Ok(statements) => statements,
        Err(error) => {
            eprintln!(
                "error: {file}:{}:{}: {}",
                error.span.line, error.span.column, error.message
            );
            process::exit(1);
        }
    };
    match evaluate(&statements) {
        Ok(output) => {
            for line in output {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!(
                "error: {file}:{}:{}: {}",
                error.span.line, error.span.column, error.message
            );
            process::exit(1);
        }
    }
}
