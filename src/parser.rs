use crate::tokenizer::{Token, Tokenizer};

#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
pub enum Connective {
    And = 0,
    Or = 1,
    Implies = 2,
    ImpliedBy = 3,
    Iff = 4,
}

#[derive(Debug)]
pub enum Node {
    Variable(usize),
    Connective(Connective, Box<Node>, Option<Box<Node>>),
    Negation(Option<Box<Node>>),
    Paren,
}

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(String),
    UnknownError,
}

#[derive(Default)]
pub struct Parser {
    pub variables: Vec<String>,
    stack: Vec<Node>,
}

// (!a | b => c) <=> (!a | !b | c)

impl Parser {
    pub fn parse_var(&mut self, n: usize) -> Result<(), ParseError> {
        let mut v = Node::Variable(n);
        while let Some(last) = self.stack.pop() {
            match last {
                Node::Negation(None) => {
                    v = Node::Negation(Some(Box::new(v)));
                    continue;
                }
                Node::Connective(_, _, _) | Node::Paren => {
                    self.stack.push(last);
                    self.stack.push(v);
                    return Ok(());
                }
                _ => return Err(ParseError::UnexpectedToken(self.variables[n].clone())),
            }
        }
        self.stack.push(v);
        Ok(())
    }

    pub fn parse_connective(&mut self, c: Connective) -> Result<(), ParseError> {
        let Some(last) = self.stack.pop() else {
            return Err(ParseError::UnexpectedToken((c as usize).to_string()));
        };

        let mut v = match last {
            Node::Paren => return Err(ParseError::UnexpectedToken((c as usize).to_string())),
            _ => last,
        };

        while let Some(llast) = self.stack.pop() {
            match llast {
                Node::Connective(lc, a, None) if lc <= c => {
                    v = Node::Connective(lc, a, Some(Box::new(v)));
                }
                Node::Negation(None) => {
                    v = Node::Negation(Some(Box::new(v)));
                }
                _ => {
                    self.stack.push(llast);
                    break;
                }
            }
        }

        self.stack.push(Node::Connective(c, Box::new(v), None));

        Ok(())
    }

    pub fn parse_negation(&mut self) -> Result<(), ParseError> {
        self.stack.push(Node::Negation(None));
        Ok(())
    }

    pub fn parse_open_paren(&mut self) -> Result<(), ParseError> {
        self.stack.push(Node::Paren);
        Ok(())
    }

    pub fn parse_close_paren(&mut self) -> Result<(), ParseError> {
        let Some(mut last) = self.stack.pop() else {
            return Err(ParseError::UnexpectedToken(String::from(")")));
        };

        while let Some(llast) = self.stack.pop() {
            match llast {
                Node::Connective(connective, node, None) => {
                    last = Node::Connective(connective, node, Some(Box::new(last)));
                }
                Node::Negation(None) => {
                    last = Node::Negation(Some(Box::new(last)));
                }
                Node::Paren => {
                    self.stack.push(last);
                    return Ok(());
                }
                _ => {
                    println!("1");
                    return Err(ParseError::UnknownError);
                }
            }
        }

        Err(ParseError::UnexpectedToken(String::from(")")))
    }

    pub fn close_off(&mut self) -> Result<Node, ParseError> {
        let Some(mut last) = self.stack.pop() else {
            return Err(ParseError::UnknownError);
        };

        while let Some(llast) = self.stack.pop() {
            match llast {
                Node::Connective(connective, node, None) => {
                    last = Node::Connective(connective, node, Some(Box::new(last)));
                }
                Node::Negation(None) => {
                    last = Node::Negation(Some(Box::new(last)));
                }
                Node::Paren => {}
                _ => {
                    return Err(ParseError::UnknownError);
                }
            }
        }

        Ok(last)
    }

    pub fn parse(&mut self, tokens: Tokenizer) -> Result<Node, ParseError> {
        for tok in tokens {
            match tok {
                Token::And => self.parse_connective(Connective::And)?,
                Token::Or => self.parse_connective(Connective::Or)?,
                Token::Implies => self.parse_connective(Connective::Implies)?,
                Token::ImpliedBy => self.parse_connective(Connective::ImpliedBy)?,
                Token::Iff => self.parse_connective(Connective::Iff)?,
                Token::Not => self.parse_negation()?,
                Token::Var(s) => {
                    let n = match self.variables.iter().position(|name| name == &s) {
                        Some(n) => n,
                        None => {
                            self.variables.push(s);
                            self.variables.len() - 1
                        }
                    };
                    self.parse_var(n)?;
                }
                Token::ParenOpen => self.parse_open_paren()?,
                Token::ParenClose => self.parse_close_paren()?,
            }
        }

        self.close_off()
    }
}
