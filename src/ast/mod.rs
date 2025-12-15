pub mod lexer;
pub mod parser;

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
            }
        }
    }

    fn visit_number(&mut self, num: &ASTNumberExpression);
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
}

pub struct ASTBinaryExpression{
    left: Box<ASTExpression>,
    operator: ASTBinaryOperator,
    right: Box<ASTExpression>,
}
pub enum ASTExpressionKind {
    Number(ASTNumberExpression),
    Binary(ASTBinaryExpression).
}

pub enum ASTBinaryOperator{
    Plus,
    Minus,
    Multiply,
    Divide,
}

pub struct ASTNumberExpression{
    number: i64,
}






