pub mod lexer;
pub more parser;

pub struct Ast {
    pub statements: Vec<ASTStatement>,
}

pub struct ASTStatement {
    kind : ASTStatementKind,
}

pub enum ASTStatementKind {
    Expression(ASRExpression),
}

pub struct ASTExpression {
    kind : ASTExpressionKind,
}

pub enum ASTExpressioinKind {
    Number(i64),
}