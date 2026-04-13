use std::fs;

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

#[derive(Debug)]
pub struct LolCompiler {
    source: Vec<char>,
    index: usize,
    lexeme: String,
    current_tok: String,
}

impl LolCompiler {
    pub fn new() -> Self {
        Self {
            source: Vec::new(),
            index: 0,
            lexeme: String::new(),
            current_tok: String::new(),
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.source.get(self.index).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek_char() {
            if c.is_whitespace() {
                self.index += 1;
            } else {
                break;
            }
        }
    }
}

impl LexicalAnalyzer for LolCompiler {
    fn get_char(&mut self) -> char {
        if self.index < self.source.len() {
            let ch = self.source[self.index];
            self.index += 1;
            ch
        } else {
            '\0'
        }
    }

    fn add_char(&mut self, c: char) {
        self.lexeme.push(c);
    }

    fn lookup(&self, s: &str) -> bool {
        matches!(
            s,
            "HAI"
                | "KTHXBYE"
                | "VISIBLE"
                | "GIMMEH"
                | "I"
                | "HAS"
                | "A"
                | "ITZ"
                | "R"
                | "SUM"
                | "OF"
                | "DIFF"
                | "PRODUKT"
                | "QUOSHUNT"
        )
    }
}

impl Compiler for LolCompiler {
    fn compile(&mut self, source: &str) {
        self.source = source.chars().collect();
        self.index = 0;
        self.lexeme.clear();
        self.current_tok.clear();

        println!("Starting compilation...");
        self.parse();
        println!("Compilation finished.");
    }

    fn next_token(&mut self) -> String {
        self.skip_whitespace();
        self.lexeme.clear();

        let ch = self.get_char();

        if ch == '\0' {
            return "EOF".to_string();
        }

        // identifier / keyword
        if ch.is_alphabetic() {
            self.add_char(ch);

            while let Some(next) = self.peek_char() {
                if next.is_alphanumeric() || next == '_' {
                    self.add_char(next);
                    self.index += 1;
                } else {
                    break;
                }
            }

            if self.lookup(&self.lexeme) {
                return self.lexeme.clone(); // keyword token
            } else {
                return format!("IDENT({})", self.lexeme);
            }
        }

        // number
        if ch.is_ascii_digit() {
            self.add_char(ch);

            while let Some(next) = self.peek_char() {
                if next.is_ascii_digit() {
                    self.add_char(next);
                    self.index += 1;
                } else {
                    break;
                }
            }

            return format!("NUMBER({})", self.lexeme);
        }

        // string literal
        if ch == '"' {
            while let Some(next) = self.peek_char() {
                self.index += 1;
                if next == '"' {
                    break;
                }
                self.add_char(next);
            }

            return format!("STRING(\"{}\")", self.lexeme);
        }

        // single-character symbols
        match ch {
            '\n' => "NEWLINE".to_string(),
            ',' => "COMMA".to_string(),
            '.' => "DOT".to_string(),
            _ => format!("UNKNOWN({})", ch),
        }
    }

    fn parse(&mut self) {
        self.set_current_token(self.next_token());

        while self.current_token() != "EOF" {
            println!("Parsing token: {}", self.current_token());
            self.set_current_token(self.next_token());
        }

        println!("Reached EOF");
    }

    fn current_token(&self) -> String {
        self.current_tok.clone()
    }

    fn set_current_token(&mut self, tok: String) {
        self.current_tok = tok;
    }
}

fn main() {
    let filename = "example.lol";

    let source = fs::read_to_string(filename)
        .expect("Failed to read source file");

    let mut compiler = LolCompiler::new();
    compiler.compile(&source);
}