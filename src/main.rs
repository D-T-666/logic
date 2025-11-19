pub mod parser;
pub mod tableaux;
pub mod tokenizer;

fn main() {
    let s = String::from("(a => b) & (b => c) & a & (c => a)");
    // let s = String::from("(a => b) & (b => a) & a");
    let tokens = tokenizer::Tokenizer::new(s.chars());
    let mut parser = parser::Parser::default();

    let res = parser.parse(tokens).unwrap();
    let formula = tableaux::transform_parse_tree_to_formula(res);
    let var_map = parser.variables;

    let mut clause = vec![formula];

    let sat = tableaux::tableaux(&mut clause);

    if sat {
        let mut res = Vec::new();
        for v in clause {
            match *v {
                tableaux::Formula::Variable(i, neg) => {
                    res.push(format!("{}{}", if neg {"!"} else {""}, var_map[i]));
                },
                _ => panic!("oi oi")
            }
        } 
        println!("the formula \"{s}\" is satisfiable: {}", res.join(", "));
    } else {
        println!("the formula \"{s}\" isn't satisfiable");
    }
}
