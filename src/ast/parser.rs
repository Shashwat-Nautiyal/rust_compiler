use crate::ast::{ASTBinaryOperator, ASTBinaryOperatorKind, ASTExpression, ASTStatement};
use crate::ast::lexer::{Lexer, Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {

    pub fn new(tokens: Vec<Token>)->Self {
        Self{
            tokens: tokens.iter().filter(|token|{
                token.kind != TokenKind::Whitespace
            }).map(|token| token.clone()).collect(), 
            current: 0
        }
    }

    pub fn from_input(input: &str) -> Self {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();

        while let Some(token) = lexer.next_token() {
            tokens.push(token);
        }

        Self::new(tokens)
    }

    fn parse_primary_expression(&mut self) -> Option<ASTExpression>{
        let token = self.consume()?;
        return match token.kind {
            TokenKind::Number(number) => {
                Some(ASTExpression::number(number))
            },
            TokenKind::LeftParen =>{
                let expr = self.parse_expression()?;
                if self.consume()?.kind != TokenKind::RightParen {
                    panic!("No closing parethesis for the expression")
                }

                Some(ASTExpression::parenthesized(expr))

            }
            _ => {
                None
            }
        }
    }

    fn parse_expression(&mut self) -> Option<ASTExpression>{
        return self.parse_binary_expression(0);
    }

    fn parse_binary_expression(&mut self, precedence: u8) -> Option<ASTExpression> {
        let mut left = self.parse_primary_expression()?;

        // this loop doesn't work when we no longer have a binary operator like '(', ')', etc.
        // therefore, no need for eof rather just end of binary operator
        while let Some(operator) = self.parse_binary_operator() {
            let operator_precedence = operator.precedence();

            // need to first evaluate the higher precedence
            if operator_precedence < precedence {
                break;
            }

            // 7 * 5 + 9 => lower precedence operator does not get consumed prematurely
            self.consume();
            
            let right = self.parse_binary_expression(operator_precedence)?;

            left = ASTExpression::binary(operator, left, right);
        }

        return Some(left);

    }

    fn parse_binary_operator(&mut self) -> Option<ASTBinaryOperator> {
        let token = self.current()?;
        let kind = match token.kind {
            TokenKind::Plus =>{
                Some(ASTBinaryOperatorKind::Plus)
            },
            TokenKind::Minus =>{
                Some(ASTBinaryOperatorKind::Minus)
            },
            TokenKind::Asterisk =>{
                Some(ASTBinaryOperatorKind::Asterisk)
            },
            TokenKind::Slash =>{
                Some(ASTBinaryOperatorKind::Slash)
            },
            _ => {
                None
            }

        };

        return kind.map(|kind| ASTBinaryOperator::new(kind, token.clone()) );

    }

    fn parse_statement(&mut self) -> Option<ASTStatement>{
        let token = self.current()?;
        if token.kind == TokenKind::Eof {
            return None;
        }
        let expr = self.parse_expression()?;
        return Some(ASTStatement::expression(expr))

    }

    pub fn next_statement(&mut self) -> Option<ASTStatement> {
        return self.parse_statement();
    }

    fn peek(&self ,offset: isize) -> Option<&Token>{
        self.tokens.get((self.current as isize + offset) as usize)
    }

    fn current(&self) -> Option<&Token> {
        self.peek(0)
    }

    fn consume(&mut self)->Option<&Token>{
        self.current += 1;
        let token = self.peek(-1)?;
        return Some(token);
    }
    
}