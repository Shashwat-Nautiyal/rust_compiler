use crate::ast::{ASTBinaryExpression, ASTBinaryOperatorKind, ASTNumberExpression, ASTVisitor};

pub struct ASTEvaluator {
    pub last_value: Option<i64>,
}

impl ASTEvaluator {
    pub fn new() -> Self {
        Self {last_value: None}
    }
}

impl ASTVisitor for ASTEvaluator {
    fn visit_number(&mut self, num: &ASTNumberExpression) {
        self.last_value = Some(num.number);
    }

    fn visit_binary_expression(&mut self, expr: &ASTBinaryExpression) {
        self.visit_expression(&expr.left);
        let left = self.last_value.unwrap();
        self.visit_expression(&expr.right);
        let right = self.last_value.unwrap();

        self.last_value = Some(match &expr.operator.kind{
            ASTBinaryOperatorKind::Plus => left + right,
            ASTBinaryOperatorKind::Minus => left - right,
            ASTBinaryOperatorKind::Asterisk => left*right,
            ASTBinaryOperatorKind::Slash => left / right,
        });
    }
}