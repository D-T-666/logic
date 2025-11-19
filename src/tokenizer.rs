use std::{iter::Peekable, str::Chars};

#[derive(Debug)]
pub enum Token {
    Not,
    And,
    Or,
    Implies,
    ImpliedBy,
    Iff,
    Var(String),
    ParenOpen,
    ParenClose,
}

pub struct Tokenizer<'a> {
    str: Peekable<Chars<'a>>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: Chars<'a>) -> Self {
        Self {
            str: input.peekable(),
        }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let mut char = self.str.next()?;

        while char.is_whitespace() {
            char = self.str.next()?;
        }

        let tok = match char {
            '|' => Some(Token::Or),
            '&' => Some(Token::And),
            '!' => Some(Token::Not),
            '=' => {
                if let Some('>') = self.str.next() {
                    Some(Token::Implies)
                } else {
                    panic!("Parsing error at IMPLIES")
                }
            }
            '<' => {
                if let Some('=') = self.str.next() {
                } else {
                    panic!("Parsing error at IFF (1)")
                }
                if let Some('>') = self.str.peek() {
                    self.str.next();
                    Some(Token::Iff)
                } else {
                    Some(Token::ImpliedBy)
                }
            }
            '(' => Some(Token::ParenOpen),
            ')' => Some(Token::ParenClose),
            _ => None,
        };

        if let Some(tok) = tok {
            return Some(tok);
        }

        let mut var_name = String::new();
        loop {
            var_name.push(char);
            if let Some(c) = self.str.peek()
                && c.is_alphanumeric()
            {
                char = *c;
                self.str.next();
                continue;
            }
            break;
        }

        Some(Token::Var(var_name))
    }
}
