#[derive(Debug, Clone)]
pub enum Term<'src> {
    Var(Var<'src>),
    Lam(Lam<'src>),
    App(App<'src>),
}

#[derive(Debug, Clone, Copy)]
pub struct Var<'src> {
    pub lit: &'src str,
    /// De Bruijn index
    pub idx: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Lam<'src> {
    pub param: Var<'src>,
    pub body: Box<Term<'src>>,
}

#[derive(Debug, Clone)]
pub struct App<'src> {
    pub lhs: Box<Term<'src>>,
    pub rhs: Box<Term<'src>>,
}

pub fn var<'src>(lit: &'src str) -> Term<'src> {
    Term::Var(Var { lit, idx: None })
}

pub fn lam<'src>(param: &'src str, body: Term<'src>) -> Term<'src> {
    Term::Lam(Lam {
        param: Var {
            lit: param,
            idx: None,
        },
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
                Term::Var(Var { lit, idx }) => match idx {
                    Some(i) => write!(f, "{}{}", lit, subscript_number(*i))?,
                    None => write!(f, "{}⁺", lit)?,
                },
                Term::Lam(Lam { param, body }) => {
                    write!(f, "λ{}.", param.lit)?;
                    inner(body, f, false)?;
                }
                Term::App(App { lhs, rhs }) => {
                    let lhs_need_paren = matches!(lhs.as_ref(), Term::Lam(_));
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

fn subscript_number(x: usize) -> String {
    const CHARS: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];

    if x == 0 {
        return CHARS[0].into();
    }

    let mut ret = Vec::new();
    let mut x = x;
    while x > 0 {
        let i = x % 10;
        x /= 10;
        ret.push(CHARS[i]);
    }

    ret.into_iter().rev().collect()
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
