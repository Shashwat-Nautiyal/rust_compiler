use ast::lexer::{TimeSpan};

pub enum DiagnosticKind {
    Error,
    Warning,
}

pub struct Diagnostic {
    pub message: Stirng,
    pub span: TimeSpan,
    pub kind : DiagnosticKind,
}

impl Diagnostic {
    pub fn new(message: String, span: TextSpan, kind: DiagnosticKind) -> Self{
        Self{message, span, kind}
    }
}

pub struct DiagnosticBag {
    pub diagnostics : Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn new() -> Self {
        Self{diagnostics: vec![]}
    }

    pub fn report_warning(&mut self, message: String, span: TextSpan){
        let warning = Diagnostic::new(message, span, DiagnosticKind::Warning);
        self.diagnostics.push(warning);
    }

    pub fn report_error(&mut self, message: String, span: TimeSpan){
        let error = Diagnostic::new(message, span, DiagnosticKind::Error);
        self.diagnostics.push(error);
    }

    pub fn report_unexpected_token(&mut self, expected: TokenKind, token: &Token, span: TimeSpan){
        self.report_error(format!("Expected <{}>, found <{}>", expected, token.kind, span));
    }
}