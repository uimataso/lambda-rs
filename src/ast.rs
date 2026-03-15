#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term<'src> {
    Var(Var<'src>),
    Lam(Lam<'src>),
    App(App<'src>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Var<'src> {
    pub lit: &'src str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lam<'src> {
    pub param: Var<'src>,
    pub body: Box<Term<'src>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App<'src> {
    pub lhs: Box<Term<'src>>,
    pub rhs: Box<Term<'src>>,
}

pub fn var<'src>(lit: &'src str) -> Term<'src> {
    Term::Var(Var { lit })
}

pub fn lam<'src>(param: &'src str, body: Term<'src>) -> Term<'src> {
    Term::Lam(Lam {
        param: Var { lit: param },
        body: Box::new(body),
    })
}

pub fn app<'src>(lhs: Term<'src>, rhs: Term<'src>) -> Term<'src> {
    Term::App(App {
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    })
}

impl std::fmt::Display for Term<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return inner(self, f, false);

        fn inner(
            term: &Term<'_>,
            f: &mut std::fmt::Formatter<'_>,
            need_paren: bool,
        ) -> std::fmt::Result {
            if need_paren {
                write!(f, "(")?;
            }

            match term {
                Term::Var(Var { lit }) => {
                    write!(f, "{}", lit)?;
                }
                Term::Lam(Lam { param, body }) => {
                    write!(f, "λ{}.", param.lit)?;
                    inner(body, f, false)?;
                }
                Term::App(App { lhs, rhs }) => {
                    let lhs_need_paren = matches!(lhs.as_ref(), Term::Lam(_));
                    // TODO: We don't need to paren the lam if it is the last term. Currently,
                    // `(λx.x) λy.y` will be displayed as `(λx.x) (λy.y)` but the last paren is
                    // unnecessary. But maybe this will be more readable?
                    let rhs_need_paren = matches!(rhs.as_ref(), Term::Lam(_) | Term::App(_));

                    inner(lhs, f, lhs_need_paren)?;
                    write!(f, " ")?;
                    inner(rhs, f, rhs_need_paren)?;
                }
            }

            if need_paren {
                write!(f, ")")?;
            }

            Ok(())
        }
    }
}

pub fn pretty_print_indent(term: &Term) {
    display_term_indent(term, 0);

    fn display_term_indent(term: &Term, indent: usize) {
        for _ in 0..indent {
            print!(" ");
        }

        match term {
            Term::Var(var) => {
                println!("Var {}", var.lit);
            }
            Term::Lam(lam) => {
                println!("Lam {}", lam.param.lit);
                display_term_indent(&lam.body, indent + 2);
            }
            Term::App(app) => {
                println!("App");
                display_term_indent(&app.lhs, indent + 2);
                display_term_indent(&app.rhs, indent + 2);
            }
        }
    }
}

pub fn pretty_print_unicode(term: &Term) {
    display_term_unicode(term, "", true);

    fn display_term_unicode(term: &Term, prefix: &str, last: bool) {
        let branch = if last { "└─ " } else { "├─ " };
        print!("{prefix}{branch}");

        let new_branch = if last { "   " } else { "│  " };
        let new_prefix = format!("{prefix}{}", new_branch);

        match term {
            Term::Var(var) => {
                println!("Var {}", var.lit);
            }
            Term::Lam(lam) => {
                println!("Lam {}", lam.param.lit);
                display_term_unicode(&lam.body, &new_prefix, true);
            }
            Term::App(app) => {
                println!("App");
                display_term_unicode(&app.lhs, &new_prefix, false);
                display_term_unicode(&app.rhs, &new_prefix, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::parse;
    use assert2::check;

    #[test]
    fn test_display_didnt_change_semantics() {
        fn check(src: &str) {
            let ori = parse(src).unwrap();
            let display = ori.to_string();
            let new = parse(&display).unwrap();

            check!(
                ori == new,
                "semantics has changed after display:\n\tori: `{}`\n\tnew: `{}`",
                src,
                display
            );
        }

        check("a b c");
        check("(a b) c");
        check("a (b c)");

        check("a b c d");
        check("(a b) c d");
        check("a (b c) d");
        check("a b (c d)");
        check("(a b c) d");
        check("a (b c d)");
        check("((a b) c) d");
        check("(a (b c)) d");
        check("a ((b c) d)");
        check("a (b (c d))");

        check("(/x.x) (/y.y) (/z.z)");
        check("(/x.x) ((/y.y) (/z.z))");
        check("(/x.x) (/y.y) (/z.z) (/w.w)");
        check("(/x.x) ((/y.y) (/z.z) (/w.w))");
        check("(/x.x) ((/y.y) ((/z.z) (/w.w)))");

        check("/x.(x y)");
        check("(/x.x) y");
        check("/x./y./z.x y z");
        check("(/x.x x) (/y.y y)");
        check("((/x.x) ((/y.y) z))");
        check("a (/y.y) b");
        check("(/f./x.f (f x)) (/y./z.y z) a");
    }
}
