#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind{
    // Literals
    Number(i64),
    // Operators
    Plus,
    Minus,
    Asterisk,
    Slash,
    Equals,
    Ampersand,
    Pipe,
    Caret,
    DoubleAsterisk,
    Percent,
    Tilde,
    GreaterThan,
    LessThan,
    GreaterThanEquals,
    LessThanEquals,
    EqualsEquals,
    BangEquals,
    // Keywords
    Let,
    If,
    Else,
    True,
    False,
    While,
    Func,
    Return,
    For,
    // Separators
    LeftParen,
    RightParen,
    OpenBrace,
    CloseBrace,
    Comma,
    Colon,
    SemiColon,
    Arrow,
    // Other
    Bad,
    Whitespace,
    Identifier,
    //for a lexeme that matches nothing
    Eof,
    

}
#[derive(Debug, PartialEq, Clone)]
pub struct TextSpan {
    pub (crate) start: usize ,
    pub (crate) end: usize,
    pub (crate) literal: String,
}

impl TextSpan {

    pub fn new(start: usize, end: usize, literal: String)-> Self{
        Self{start, end, literal}
    }

    pub fn length(&self)-> usize {
        self.end - self.start
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub (crate) kind: TokenKind,
    pub (crate) span: TextSpan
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

    pub fn consume_identifier(&mut self) -> String{
        let mut identifier = "".to_string();
        while let Some(ch) = self.current_char() {
            if Self::is_identifier_start(&ch) {
                identifier.push(ch);
                self.consume();
            }else{
                break;
            }
        }
        identifier
       
    }

    pub fn consume_operator(&mut self)-> TokenKind{
        let c = self.consume().unwrap();
        match c {
            '+' => TokenKind::Plus,
            '-' => self.lex_potential_double_char_operator('>', TokenKind::Minus, TokenKind::Arrow),
            '*' => self.lex_potential_double_char_operator(
                '*',
                TokenKind::Asterisk,
                TokenKind::DoubleAsterisk,
            ),
            '%' => TokenKind::Percent,
            '/' => TokenKind::Slash,
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '=' => self.lex_potential_double_char_operator(
                '=',
                TokenKind::Equals,
                TokenKind::EqualsEquals,
            ),
            '&' => TokenKind::Ampersand,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '~' => TokenKind::Tilde,
            '>' => self.lex_potential_double_char_operator(
                '=',
                TokenKind::GreaterThan,
                TokenKind::GreaterThanEquals,
            ),
            '<' => self.lex_potential_double_char_operator(
                '=',
                TokenKind::LessThan,
                TokenKind::LessThanEquals,
            ),
            '!' => {
                self.lex_potential_double_char_operator('=', TokenKind::Bad, TokenKind::BangEquals)
            }
            '{' => TokenKind::OpenBrace,
            '}' => TokenKind::CloseBrace,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            ';' => TokenKind::SemiColon,

            _ => TokenKind::Bad,
        }
    }

    pub fn lex_potential_double_char_operator(
        &mut self, 
        expected: char, 
        char1_kind: TokenKind, 
        char2_kind: TokenKind
    ) -> TokenKind{
        if let Some(next) = self.current_char(){
            if next == expected {
                self.consume();
                char2_kind
            }else{
                char1_kind
            }
        }else{
            char1_kind
        }
    }

    pub fn is_number_start(c: &char) -> bool {
        c.is_digit(10)
    }

    pub fn is_identifier_start(c: &char)->bool {
        c.is_alphabetic() || c == &'_'
    }

    pub fn is_whitespace(c: &char) -> bool {
        return *c == ' ';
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
                    TokenKind::Eof, 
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

            }else if Self::is_identifier_start(&c){
                let identifier = self.consume_identifier();
                kind = match identifier.as_str() {
                    "let" => TokenKind::Let,
                    "for" => TokenKind::For,
                    "if" => TokenKind::If,
                    "else" => TokenKind::Else,
                    "true" => TokenKind::True,
                    "false" => TokenKind::False,
                    "while" => TokenKind::While,
                    "func" => TokenKind::Func,
                    "return" => TokenKind::Return,
                    _ => TokenKind::Identifier,
                }
            }
            else{
                kind = self.consume_operator();
                
            }

            let end = self.current_pos;
            let literal = self.input[start..end].to_string();
            let span = TextSpan::new(start, end, literal);
            Token::new(kind, span)
        })
        

    }
} 