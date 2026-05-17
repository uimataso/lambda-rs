// term := atom { atom }
// atom := IDENT
//       | λ IDENT . term
//       | (term)

use std::iter;

use crate::{
    ast::*,
    lexer::{Lexer, Token},
};

pub fn parse<'src>(src: &'src str) -> Option<Term<'src>> {
    let mut lexer = Lexer::new(src).peekable();
    let term = parse_term(&mut lexer);

    if let Some(t) = lexer.peek() {
        panic!("parser: unexpected token: {:?}", t);
    }

    term
}

pub fn apply_de_bruijn_index<'src>(term: &mut Term<'src>) {
    fn inner<'src>(term: &mut Term<'src>, vars: &mut Vec<&'src str>) {
        match term {
            Term::Var(Var { lit, idx }) => {
                let new_idx = vars.iter().rposition(|x| x == lit).map(|i| vars.len() - i);
                *idx = new_idx;
            }
            Term::Lam(Lam { param, body }) => {
                param.idx = Some(0);
                vars.push(param.lit);
                inner(body, vars);
                vars.pop();
            }
            Term::App(App { lhs, rhs }) => {
                inner(lhs, vars);
                inner(rhs, vars);
            }
        }
    }

    inner(term, &mut Vec::new())
}

type LexerIter<'src> = iter::Peekable<Lexer<'src>>;

fn expect_token<'src>(lexer: &mut LexerIter<'src>, token: Token<'_>) -> Option<Token<'src>> {
    let t = lexer.next()?;
    if t == token { Some(t) } else { None }
}

fn expect_token_ident<'src>(lexer: &mut LexerIter<'src>) -> Option<&'src str> {
    match lexer.next()? {
        Token::Ident(lit) => Some(lit),
        _ => None,
    }
}

fn parse_term<'src>(lexer: &mut LexerIter<'src>) -> Option<Term<'src>> {
    let mut term = parse_atom(lexer)?;

    while let Some(next_atom) = parse_atom(lexer) {
        term = Term::App(App {
            lhs: Box::new(term),
            rhs: Box::new(next_atom),
        });
    }

    apply_de_bruijn_index(&mut term);

    Some(term)
}

fn parse_atom<'src>(lexer: &mut LexerIter<'src>) -> Option<Term<'src>> {
    let term = match lexer.peek()? {
        Token::Lambda => Term::Lam(parse_lam(lexer)?),
        Token::Ident(_) => Term::Var(parse_var(lexer)?),
        Token::OpenParen => parse_paren(lexer)?,

        _ => return None,
    };
    Some(term)
}

fn parse_lam<'src>(lexer: &mut LexerIter<'src>) -> Option<Lam<'src>> {
    expect_token(lexer, Token::Lambda)?;
    let param_lit = expect_token_ident(lexer)?;
    expect_token(lexer, Token::Dot)?;
    let body = parse_term(lexer)?;

    Some(Lam {
        param: Var {
            lit: param_lit,
            idx: None,
        },
        body: Box::new(body),
    })
}

fn parse_var<'src>(lexer: &mut LexerIter<'src>) -> Option<Var<'src>> {
    let lit = expect_token_ident(lexer)?;
    Some(Var { lit, idx: None })
}

fn parse_paren<'src>(lexer: &mut LexerIter<'src>) -> Option<Term<'src>> {
    expect_token(lexer, Token::OpenParen)?;
    let term = parse_term(lexer)?;
    expect_token(lexer, Token::CloseParen)?;
    Some(term)
}
