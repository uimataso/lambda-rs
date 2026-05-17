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
}
