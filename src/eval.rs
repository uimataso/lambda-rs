use crate::ast::*;

/// check if two terms are α-equivalence
pub fn equivalence(a: &Term, b: &Term) -> bool {
    match (a, b) {
        (Term::Var(var_a), Term::Var(var_b)) => match (var_a.idx, var_b.idx) {
            (Some(idx_a), Some(idx_b)) => idx_a == idx_b,
            (None, None) => var_a.lit == var_b.lit,
            _ => false,
        },
        (Term::Lam(lam_a), Term::Lam(lam_b)) => equivalence(&lam_a.body, &lam_b.body),
        (Term::App(app_a), Term::App(app_b)) => {
            equivalence(&app_a.lhs, &app_b.lhs) && equivalence(&app_a.rhs, &app_b.rhs)
        }
        _ => false,
    }
}

/// β-reduction given term
pub fn reduce<'src>(term: &Term<'src>) -> Term<'src> {
    match term {
        Term::Var(var) => Term::Var(*var),
        Term::Lam(lam) => {
            let new_body = reduce(&lam.body);
            Term::Lam(Lam {
                param: lam.param,
                body: Box::new(new_body),
            })
        }
        Term::App(App { lhs, rhs }) => {
            let new_lhs = reduce(lhs);
            let new_rhs = reduce(rhs);

            match new_lhs {
                Term::Lam(lam) => reduce(&apply(&lam, &new_rhs)),
                _ => Term::App(App {
                    lhs: Box::new(new_lhs),
                    rhs: Box::new(new_rhs),
                }),
            }
        }
    }
}

/// apply term into a lambda function
pub fn apply<'src>(lam: &Lam<'src>, term: &Term<'src>) -> Term<'src> {
    fn inner<'src>(body: &Term<'src>, to: &Term<'src>, cur_level: usize) -> Term<'src> {
        match body {
            Term::Var(Var { lit, idx }) => match idx {
                Some(idx) if *idx == cur_level + 1 => shift(to, cur_level),
                Some(idx) if *idx > cur_level + 1 => Term::Var(Var {
                    lit,
                    idx: Some(idx - 1),
                }),
                _ => Term::Var(Var { lit, idx: *idx }),
            },
            Term::Lam(Lam { param, body }) => {
                let new_body = inner(body, to, cur_level + 1);
                Term::Lam(Lam {
                    param: *param,
                    body: Box::new(new_body),
                })
            }
            Term::App(App { lhs, rhs }) => {
                let new_lhs = inner(lhs, to, cur_level);
                let new_rhs = inner(rhs, to, cur_level);
                Term::App(App {
                    lhs: Box::new(new_lhs),
                    rhs: Box::new(new_rhs),
                })
            }
        }
    }

    inner(&lam.body, term, 0)
}

fn shift<'src>(term: &Term<'src>, shi: usize) -> Term<'src> {
    fn inner<'src>(term: &Term<'src>, shi: usize, cur_level: usize) -> Term<'src> {
        match term {
            Term::Var(Var { lit, idx }) => match idx {
                Some(idx) if *idx > cur_level => Term::Var(Var {
                    lit,
                    idx: Some(idx + shi),
                }),
                _ => Term::Var(Var { lit, idx: *idx }),
            },
            Term::Lam(Lam { param, body }) => {
                let new_body = inner(body, shi, cur_level + 1);
                Term::Lam(Lam {
                    param: *param,
                    body: Box::new(new_body),
                })
            }
            Term::App(App { lhs, rhs }) => {
                let new_lhs = inner(lhs, shi, cur_level);
                let new_rhs = inner(rhs, shi, cur_level);
                Term::App(App {
                    lhs: Box::new(new_lhs),
                    rhs: Box::new(new_rhs),
                })
            }
        }
    }

    inner(term, shi, 0)
}

#[cfg(test)]
mod tests {
    use assert2::check;

    use crate::parser::parse;

    use super::*;

    #[test]
    fn test_alpha_equivalence() {
        fn check_eq(a: &str, b: &str) {
            let a_term = parse(a).unwrap();
            let b_term = parse(b).unwrap();
            let res = equivalence(&a_term, &b_term);
            check!(res, "{a} == {b}");
        }

        fn check_ne(a: &str, b: &str) {
            let a_term = parse(a).unwrap();
            let b_term = parse(b).unwrap();
            let res = equivalence(&a_term, &b_term);
            check!(!res, "{a} != {b}");
        }

        check_eq("/x.x", "/y.y");
        check_eq("/x./y.x", "/a./b.a");
        check_eq("/x./y.y", "/a./b.b");
        check_eq("/x.(x z)", "/y.(y z)");

        check_ne("/x.x", "/x.y");
        check_ne("/x.(x w)", "/y.(y z)");
    }

    #[test]
    fn test_beta_reduction() {
        fn check(ori: &str, expected: &str) {
            println!();
            println!("{ori}");
            let term = parse(ori).unwrap();
            let expected_term = parse(expected).unwrap();
            let reduced = reduce(&term);
            check!(
                equivalence(&reduced, &expected_term),
                "{ori} => {reduced} | {expected}"
            );
        }

        check("/x.x", "/x.x");
        check("(/x.x) z", "z");

        // important case
        check("/x.((/y.x y) a)", "/x.x a");
        check("(/x./y.x) y", "/z.y");
        check("/x.(/y./z.y z) x", "/x.(/z.x z)");

        check("/x.((/y.x (/z.z y)) a)", "/x.x (/z.z a)");
        check("(/x.x) ((/y.y) z)", "z");
        check("(/x./y.(x y)) a b", "(a b)");
        check("(/x./y.x) a b", "a");

        check("(/x.(x x)) y", "(y y)");
        check("(/x./y.(x y)) z", "/y.(z y)");
        check("(/x./y.(y x)) z", "/y.(y z)");
    }
}
