use std::collections::HashMap;
use std::{env};
use std::path::Path;
use std::fs;


type F = fn(i32) -> i32;
type LexemePair = (String, Option<F>) ;
struct CompilerData{
    source: Vec<char>,
    hashmap: HashMap<string, string>(),
}

struct LexerData{
    potentialtoken: String,
    index: usize,
    
}



pub trait Compiler {
/// Begin the compilation process (entry point).
fn compile(&mut self, source: &str);
/// Get the next token from the lexical analyzer.
fn next_token(&mut self) -> String;
/// Run the syntax analyzer starting from <lolcode>.
fn parse(&mut self);
/// Get the current token being processed.
fn current_token(&self) -> String;
/// Set the current token (typically used internally).
fn set_current_token(&mut self, tok: String);
}

pub trait LexicalAnalyzer {
/// Return the next character from the input.
/// If input is exhausted, should terminate the program.
fn get_char(&mut self) -> char;
/// Add a character to the current potential token.
fn add_char(&mut self, c: char);
/// Lookup a potential token to determine if it is valid.
/// Returns true if a valid token/lexeme, false otherwise.
fn lookup(&self, s: &str) -> bool;
}

impl LexicalAnalyzer for LexerData{
    fn get_char(&mut self) -> char {
        if self.index < self.fulltext.len(){
            self.index += 1;
            return self.fulltext[self.index];
        }else { return '\0'}
       
    }

    fn add_char(&mut self, c: char){
        self.potentialtoken.push(c);
    }

    fn lookup(&self, s: &str) -> bool {
        return self.map.contains_key(s);
    }
}

impl Compiler for CompilerData{
 fn compile(&mut self, source: &str) {

    //Check to make sure that if there is an extension on the file it is "lol"
    let path = Path::new(source);
    if path.extension().and_then(|s| s.to_str()) != Some("lol") {
        println!("This is not a LolCodeMarkDown file!");
        return;
    }

    self.source = fs::read_to_string(path)
    .expect("Failed to read file")
    .chars()
    .collect::<Vec<char>>();

    




    
    let lexer: LexerData = LexerData {
        potentialtoken: String::new(),
        index: 0
    };

 }


}

fn main() {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];

    let mut compiler = CompilerData {
        source: Vec::<char>::new(),
    };
    
    compiler.compile(filename);
}

