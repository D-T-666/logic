use crate::parser::{Connective, Node};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Formula {
    Variable(usize, bool),
    Connective(Connective, Rc<Formula>, Rc<Formula>),
    Negation(Rc<Formula>),
}

#[derive(Debug)]
pub enum Decomposition {
    Alpha(Rc<Formula>, Rc<Formula>),
    Beta(Rc<Formula>, Rc<Formula>),
    Single(Rc<Formula>),
}

pub fn transform_parse_tree_to_formula(root: Node) -> Rc<Formula> {
    match root {
        Node::Variable(n) => {
            let res = Formula::Variable(n, false);
            Rc::new(res)
        }
        Node::Connective(connective, l, Some(r)) => {
            let l = transform_parse_tree_to_formula(*l);
            let r = transform_parse_tree_to_formula(*r);
            let res = Formula::Connective(connective, l, r);
            Rc::new(res)
        }
        Node::Negation(Some(inner)) => {
            let inner = transform_parse_tree_to_formula(*inner);
            let res = Formula::Negation(inner);
            Rc::new(res)
        }
        _ => panic!("this should not be here"),
    }
}

pub fn decompose(formula: &Rc<Formula>) -> Option<Decomposition> {
    use Connective::*;
    use Decomposition::*;
    match &**formula {
        Formula::Variable(_, _) => None,
        Formula::Connective(connective, l, r) => Some(match connective {
            And => Alpha(Rc::clone(l), Rc::clone(r)),
            Or => Beta(Rc::clone(l), Rc::clone(r)),
            Implies => Beta(Rc::new(Formula::Negation(Rc::clone(l))), Rc::clone(r)),
            ImpliedBy => Beta(Rc::new(Formula::Negation(Rc::clone(r))), Rc::clone(l)),
            Iff => Alpha(
                Rc::new(Formula::Connective(Implies, Rc::clone(r), Rc::clone(l))),
                Rc::new(Formula::Connective(Implies, Rc::clone(l), Rc::clone(r))),
            ),
        }),
        Formula::Negation(formula1) => Some(match &**formula1 {
            Formula::Variable(n, neg) => Single(Rc::new(Formula::Variable(*n, !neg))),
            Formula::Negation(formula) => Single(Rc::clone(formula)),
            Formula::Connective(connective, l, r) => match connective {
                And => Beta(
                    Rc::new(Formula::Negation(Rc::clone(l))),
                    Rc::new(Formula::Negation(Rc::clone(r))),
                ),
                Or => Alpha(
                    Rc::new(Formula::Negation(Rc::clone(l))),
                    Rc::new(Formula::Negation(Rc::clone(r))),
                ),
                Implies => Alpha(Rc::clone(l), Rc::new(Formula::Negation(Rc::clone(r)))),
                ImpliedBy => Alpha(Rc::clone(r), Rc::new(Formula::Negation(Rc::clone(l)))),
                Iff => Beta(
                    Rc::new(Formula::Negation(Rc::new(Formula::Connective(
                        Implies,
                        Rc::clone(r),
                        Rc::clone(l),
                    )))),
                    Rc::new(Formula::Negation(Rc::new(Formula::Connective(
                        Implies,
                        Rc::clone(l),
                        Rc::clone(r),
                    )))),
                ),
            },
        }),
    }
}

/// Returns true if the clause is satisfiable
pub fn tableaux(clause: &mut Vec<Rc<Formula>>) -> bool {
    let mut is_leaf = true;
    for i in 0..clause.len() {
        if let Some(d) = decompose(&clause[i]) {
            let ci = clause.remove(i);
            is_leaf = false;
            match d {
                Decomposition::Alpha(l, r) => {
                    let len = clause.len();
                    if !clause.contains(&l) { clause.push(l) };
                    if !clause.contains(&r) { clause.push(r) };
                    if tableaux(clause) {
                        return true;
                    }
                    while clause.len() > len { clause.pop(); }
                }
                Decomposition::Beta(l, r) => {
                    let push = !clause.contains(&l);
                    if push {
                        clause.push(l);
                    };
                    if tableaux(clause) {
                        return true;
                    }
                    if push {
                        clause.pop();
                    }

                    let push = !clause.contains(&r);
                    if push {
                        clause.push(r);
                    };
                    if tableaux(clause) {
                        return true;
                    }
                    if push {
                        clause.pop();
                    }
                }
                Decomposition::Single(f) => {
                    let push = !clause.contains(&f);
                    if push {
                        clause.push(f);
                    };
                    if tableaux(clause) {
                        return true;
                    }
                    if push {
                        clause.pop();
                    }
                }
            };
            clause.insert(i, ci);
            break;
        }
    }

    if is_leaf {
        for a in &*clause {
            for b in &*clause {
                let Formula::Variable(a, an) = &**a else { continue; };
                let Formula::Variable(b, bn) = &**b else { continue; };

                if a == b && an != bn {
                    return false;
                }
            }
        }
        return true;
    }

    false
}
