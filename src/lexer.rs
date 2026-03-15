use std::{iter, str};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'src> {
    Lambda,
    Dot,
    Ident(&'src str),
    OpenParen,
    CloseParen,
}

pub struct Lexer<'src> {
    src: &'src str,
    chars: iter::Peekable<str::CharIndices<'src>>,

    line_count: usize,
    char_count: usize,
}

impl<'src> Lexer<'src> {
    pub fn new(src: &'src str) -> Self {
        let chars = src.char_indices().peekable();
        Self {
            src,
            chars,
            line_count: 0,
            char_count: 0,
        }
    }

    pub fn next_token(&mut self) -> Option<Token<'src>> {
        while let Some((idx, ch)) = self.next_char() {
            match ch {
                ' ' | '\n' | '\r' | '\t' => continue,

                'λ' | '/' => return Some(Token::Lambda),
                '.' => return Some(Token::Dot),
                '(' => return Some(Token::OpenParen),
                ')' => return Some(Token::CloseParen),

                c if Self::is_ident_char(c) => {
                    let start_idx = idx;
                    let mut end_idx = idx + c.len_utf8();

                    while let Some((_, c)) = self.peek_char() {
                        if !Self::is_ident_char(c) {
                            break;
                        }
                        self.next_char();
                        end_idx += c.len_utf8();
                    }

                    let lit = &self.src[start_idx..end_idx];
                    return Some(Token::Ident(lit));
                }

                c => {
                    panic!(
                        "lexer: {}:{} unexpected char: {}",
                        self.line_count, self.char_count, c
                    );
                }
            }
        }

        None
    }

    fn peek_char(&mut self) -> Option<(usize, char)> {
        self.chars.peek().copied()
    }

    fn next_char(&mut self) -> Option<(usize, char)> {
        let (idx, ch) = self.chars.next()?;

        match ch {
            '\n' => {
                self.line_count += 1;
                self.char_count = 0;
            }
            _ => {
                self.char_count += 1;
            }
        }

        Some((idx, ch))
    }

    fn is_ident_char(c: char) -> bool {
        c.is_ascii_alphanumeric() || c == '_'
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

#[cfg(test)]
mod tests {
    use assert2::check;

    use super::*;

    #[test]
    fn test_lexer() {
        use Token::*;

        fn check(src: &str, expect: Vec<Token>) {
            let lexed: Vec<_> = Lexer::new(src).collect();
            check!(lexed == expect);
        }

        check("/x.x", vec![Lambda, Ident("x"), Dot, Ident("x")]);
        check(
            "/x.(x x)",
            vec![
                Lambda,
                Ident("x"),
                Dot,
                OpenParen,
                Ident("x"),
                Ident("x"),
                CloseParen,
            ],
        );
        check("abc 123", vec![Ident("abc"), Ident("123")]);
        check("abc  \n 123", vec![Ident("abc"), Ident("123")]);
        check("abc.123", vec![Ident("abc"), Dot, Ident("123")]);
    }
}
