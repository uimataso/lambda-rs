use crate::ast::*;

pub fn reduce<'src>(term: &Term<'src>) -> Term<'src> {
    match term {
        Term::Var(var) => Term::Var(*var),
        Term::Lam(Lam { param, body }) => {
            let body = reduce(body);
            Term::Lam(Lam {
                param: *param,
                body: Box::new(body),
            })
        }
        Term::App(App { lhs, rhs }) => {
            let lhs = reduce(lhs);
            let rhs = reduce(rhs);

            match lhs {
                Term::Lam(Lam { param, body }) => reduce(&apply(&body, param, rhs)),
                _ => Term::App(App {
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                }),
            }
        }
    }
}

pub fn apply<'src>(term: &Term<'src>, from: Var<'src>, to: Term<'src>) -> Term<'src> {
    match term {
        Term::Var(var) => {
            if *var == from {
                to
            } else {
                Term::Var(*var)
            }
        }
        Term::Lam(Lam { param, body }) => {
            let body = apply(body, from, to);
            Term::Lam(Lam {
                param: *param,
                body: Box::new(body),
            })
        }
        Term::App(App { lhs, rhs }) => {
            let lhs = apply(lhs, from, to.clone());
            let rhs = apply(rhs, from, to);
            Term::App(App {
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            })
        }
    }
}
