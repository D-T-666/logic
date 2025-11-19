pub mod parser;
pub mod tableaux;
pub mod tokenizer;

fn main() {
    let s = String::from("!((p => q) & (!p => !q))");
    let tokens = tokenizer::Tokenizer::new(s.chars());
    let mut parser = parser::Parser::default();

    let res = parser.parse(tokens).unwrap();
    let formula = tableaux::transform_parse_tree_to_formula(res);
    let sat = tableaux::tableaux(&mut vec![formula]);
    println!(
        "the formula  \"{s}\"  {} satisfiable",
        if sat { "is" } else { "isn't" }
    );
}
