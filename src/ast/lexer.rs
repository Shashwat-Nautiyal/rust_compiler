#[derive(Debug)]
pub enum TokenKind{
    Identifier,
    Number(i64),
    LeftParem,
    RightParem,
    Plus,
    Minus,
    Mult,
    Slash,
    Asterisk,
    EOF,
    Bad,  // for a lexeme that matches nothing
    Whitespace,

}
#[derive(Debug)]
struct TextSpan {
    start: usize ,
    end: usize,
    literal: String,
}

impl TextSpan {

    pub fn new(start: usize, end: usize, literal: String)-> Self{
        Self{start, end, literal}
    }

    pub fn length(&self)-> usize {
        self.end - self.start
    }
}

#[derive(Debug)]
pub struct Token {
    kind: TokenKind,
    span: TextSpan
}

impl Token {

    pub fn new(kind: TokenKind, span: TextSpan)->Self{
        Self{kind, span}
    }
}
pub struct Lexer<'a> {
    input: &'a str,
    current_pos: usize, // using iterator will be more efficient
}

// it is gonna read the input, categorise them and then return tokens

impl<'a> Lexer<'a> {

    pub fn new(input: &'a str) -> Self {
        Self { input, current_pos: 0 }
    }

    // ensuring this is never called when current_pos >= input.len()
    // unwarp() will crash & panic in that case
    pub fn current_char(&self) -> Option<char>{
        self.input.chars().nth(self.current_pos)
    }

    pub fn consume(&mut self) -> Option<char> {
        
        if self.current_pos >= self.input.len() {
            return None;
        }
        let c = self.current_char();
        self.current_pos += 1;
        c
    }

    pub fn consume_number(&mut self) -> i64 {
        let mut number = 0;
        while let Some(c) = self.current_char() {
            if c.is_digit(10) {
                self.consume().unwrap();
                number = number * 10 + c.to_digit(10).unwrap() as i64;
            } else {
                break;
            }
        }
        number
    }

    pub fn is_number_start(c: &char) -> bool {
        c.is_digit(10)
    }

    pub fn is_whitespace(c: &char) -> bool {
        return *c == ' ';
    }

    pub fn consume_parenthesis(&mut self)-> TokenKind{
        let c = self.consume().unwrap();
        match c {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Asterisk,
            '/' => TokenKind::Slash,
            '(' => TokenKind::LeftParem,
            ')' => TokenKind::RightParem,
            _   => TokenKind::Bad
        }
    }

    pub fn next_token(&mut self) -> Option<Token> {
        if self.current_pos > self.input.len() {
            return None;
        }

        if self.current_pos == self.input.len() {
            let eof_char = '\0';
            self.current_pos += 1;
            return Some(
                Token::new(
                    TokenKind::EOF, 
                    TextSpan {start: 0, end: 0, literal: (eof_char.to_string()) }
                ));
        }

        let c = self.current_char();
        return c.map(|c| {
            let start = self.current_pos;
            let mut kind = TokenKind::Bad;
            

            if Self::is_number_start(&c) {

                let number = self.consume_number();
                kind = TokenKind::Number(number);

            }else if Self::is_whitespace(&c){
                self.consume();
                kind = TokenKind::Whitespace;

            }else{
                kind = self.consume_parenthesis();
                
            }

            let end = self.current_pos;
            let literal = self.input[start..end].to_string();
            let span = TextSpan::new(start, end, literal);
            Token::new(kind, span)
        })
        

    }
} 