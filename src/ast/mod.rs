use crate::ast::lexer::Token;

pub mod lexer;
pub mod parser;
pub mod evaluator;

pub struct Ast {
    pub statements: Vec<ASTStatement>,
}

impl Ast {
    pub fn new() -> Self{
        Self { statements: Vec::new() }
    }

    pub fn add_statement(&mut self, statement: ASTStatement){
        self.statements.push(statement);
    }

    pub fn visit(&self, visitor: &mut dyn ASTVisitor){
        for statement in &self.statements {{
            visitor.visit_statement(statement);
        }}
    }

    pub fn visualize(&self)->(){
        let mut printer = ASTPrinter{indent: 0};
        self.visit(&mut printer);
    }

}

pub trait ASTVisitor {
    fn visit_statement(&mut self, stmt: &ASTStatement){
        self.do_visit_statement(stmt);
    }
    fn do_visit_statement(&mut self, stmt: &ASTStatement){
        match &stmt.kind {
            ASTStatementKind::Expression(expr) =>{
                self.visit_expression(expr)
            }
        }
    }
    fn visit_expression(&mut self, expr: &ASTExpression){
        self.do_visit_expression(expr);
    }
    fn do_visit_expression(&mut self, expr: &ASTExpression){
        match &expr.kind {
            ASTExpressionKind::Number(num)=>{
                self.visit_number(num);
            },
            ASTExpressionKind::Binary(expr) => {
                self.visit_binary_expression(expr);
            },
            ASTExpressionKind::Parenthesized(expr)=> {
                self.visit_parenthesized_expression(expr);
            }

        }
    }

    fn visit_number(&mut self, num: &ASTNumberExpression);

    fn visit_binary_expression(&mut self, expr: &ASTBinaryExpression){
        self.visit_expression(&expr.left);
        self.visit_expression(&expr.right);

    }

    fn visit_parenthesized_expression(&mut self, expr: &ASTParenthesizedExpression){
        self.visit_expression(&expr.expression);
    }


}

pub struct ASTPrinter {
    indent: usize,
}

impl ASTPrinter {
    fn print_with_indent(&mut self, text: &str){
        println!("{}{}", " ".repeat(self.indent), text);
    }
}

const LEVEL_INDENT: usize = 2;

impl ASTVisitor for ASTPrinter {
    fn visit_statement(&mut self, stmt: &ASTStatement) {
        self.print_with_indent("Statement:");
        self.indent += LEVEL_INDENT;
        ASTVisitor::do_visit_statement(self, stmt);
        self.indent -= LEVEL_INDENT;
    }

    fn visit_expression(&mut self, expr: &ASTExpression) {
        self.print_with_indent("Expression:");
        self.indent += LEVEL_INDENT;
        ASTVisitor::do_visit_expression(self, expr);
        self.indent -= LEVEL_INDENT;
    }

    fn visit_number(&mut self, number: &ASTNumberExpression) {
        self.print_with_indent(&format!("Number: {}", number.number));
    }

    fn visit_binary_expression(&mut self, expr: &ASTBinaryExpression){
        self.print_with_indent("Binary Expression:");
        self.indent += LEVEL_INDENT;
        self.print_with_indent(&format!("Operator: {:?}", expr.operator.kind));
        self.visit_expression(&expr.left);
        self.visit_expression(&expr.right);
        self.indent -= LEVEL_INDENT;
    }

    fn visit_parenthesized_expression(&mut self, expr: &ASTParenthesizedExpression) {
        self.print_with_indent("Parenthesized Expression:");
        self.indent += LEVEL_INDENT;
        self.visit_expression(&expr.expression);
        self.indent -= LEVEL_INDENT;

    }
}
pub struct ASTStatement {
    kind : ASTStatementKind,
}

impl ASTStatement {

    pub fn new(kind: ASTStatementKind)->Self {
        Self { kind }
    }

    pub fn expression(expr: ASTExpression) -> Self {
        Self {kind : ASTStatementKind::Expression(expr)}
    }
}

pub enum ASTStatementKind {
    Expression(ASTExpression),
}
pub struct ASTExpression {
    kind : ASTExpressionKind,
}

impl ASTExpression {
    pub fn new(kind: ASTExpressionKind) -> Self{
        Self {kind}
    }

    pub fn number(num: i64) -> Self {
        Self { kind: ASTExpressionKind::Number(ASTNumberExpression { number: num }) }
    }

    pub fn binary(operator: ASTBinaryOperator, left: ASTExpression, right: ASTExpression) -> Self {
        Self { kind: ASTExpressionKind::Binary(ASTBinaryExpression{operator, left: Box::new(left), right: Box::new(right)}) }
    }

    pub fn parenthesized(expr: ASTExpression) -> Self {
        Self { kind: ASTExpressionKind::Parenthesized(ASTParenthesizedExpression { expression: Box::new(expr) }) }
    }
}

pub enum ASTExpressionKind {
    Number(ASTNumberExpression),
    Binary(ASTBinaryExpression),
    Parenthesized(ASTParenthesizedExpression),
}

pub struct ASTNumberExpression{
    number: i64,
}
pub struct ASTBinaryExpression{
    operator: ASTBinaryOperator,
    left: Box<ASTExpression>,
    right: Box<ASTExpression>,
}

pub struct ASTBinaryOperator {
    kind: ASTBinaryOperatorKind,
    token: Token,
}

impl ASTBinaryOperator {
    pub fn new(kind:ASTBinaryOperatorKind, token: Token) -> Self {
        Self { kind: kind, token: token }
    }

    pub fn precedence(&self) -> u8{
        match self.kind {
            ASTBinaryOperatorKind::Plus => 1,
            ASTBinaryOperatorKind::Minus => 1,
            ASTBinaryOperatorKind::Asterisk => 2,
            ASTBinaryOperatorKind::Slash => 2
        }
    }
}

#[derive(Debug)]
pub enum ASTBinaryOperatorKind{
    Plus,
    Minus,
    Asterisk,
    Slash,
}

pub struct ASTParenthesizedExpression{
    expression: Box<ASTExpression>,
}



