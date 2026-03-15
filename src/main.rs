#![allow(dead_code)]

mod ast;
mod lexer;
mod parser;

fn main() {
    let src = "(/x.x z) /y.w /w.w x y z";
    // let src = "(/x.x) y";
    // let src = "(/x.(/y.x y) a) b";
    // let src = "(/x.x) (/y.y)";

    let term = parser::parse(src).unwrap();
    println!("{}", &src);
    println!("->");
    println!("{}", term);

    ast::pretty_print_unicode(&term);
}
