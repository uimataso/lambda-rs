#![allow(dead_code)]

mod ast;
mod eval;
mod lexer;
mod parser;

fn main() {
    // let src = "(/x.x z) /y.w /w.w x y z";
    // let src = "(/x.x) y";
    // let src = "(/x.(/y.x y) a) b";
    // let src = "(/x.x) (/y.y)";
    let src = "λa.λb. a ((λx.λy. x (λn.λv.λw. v (n v w)) y) b) 0";

    let term = parser::parse(src).unwrap();
    println!("{}", &src);
    println!("->");
    println!("{}", term);

    ast::pretty_print_unicode(&term);

    // let reduced = eval::reduce(&term);
    //
    // println!("reduced:");
    // println!("{}", reduced);
    // ast::pretty_print_unicode(&reduced);
}
