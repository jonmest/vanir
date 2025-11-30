mod eval;
mod expr;
mod parser;
use crate::eval::eval;
use crate::parser::parser;
use chumsky::prelude::*;

fn main() {
    let src = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    match parser().parse(&src).into_result() {
        Ok(ast) => match eval(&ast, &mut Vec::new(), &mut Vec::new()) {
            Ok(output) => println!("{}", output),
            Err(eval_err) => println!("evaluation error: {}", eval_err),
        },
        Err(parse_err) => parse_err
            .into_iter()
            .for_each(|e| println!("parse error: {}", e)),
    }
}
