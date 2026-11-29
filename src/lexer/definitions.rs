use std::fmt::Display;

use crate::lexer::definitions::LexErrors::{
    FailedToProcessLine, InvalidIdentifier, InvalidIntLiteral, InvalidModulePointer,
    InvalidStringLiteral,
};

// the members of source location are kept private to prevent accidental mutation
#[derive(Debug, Clone, Copy)]
pub struct SourceLocation {
    line: usize,
    column: usize,
    size: usize,
}

// Source location members are only accessed through functions to prevent state corruption even accidentally
impl SourceLocation {
    pub fn new(line: usize, column: usize, size: usize) -> Self {
        Self { line, column, size }
    }

    pub fn get_line(&self) -> usize {
        self.line
    }

    pub fn get_columm(&self) -> usize {
        self.column
    }

    pub fn get_size(&self) -> usize {
        self.size
    }
}

#[derive(Debug)]
pub enum Token {
    Import {
        source: SourceLocation,
    },
    Lambda {
        source: SourceLocation,
    },
    Phi {
        source: SourceLocation,
    },
    Psi {
        source: SourceLocation,
    },
    Tau {
        source: SourceLocation,
    },
    Iota {
        source: SourceLocation,
    },
    Omega {
        source: SourceLocation,
    },
    Rho {
        source: SourceLocation,
    },
    Xi {
        source: SourceLocation,
    },
    Eta {
        source: SourceLocation,
    },
    Delta {
        source: SourceLocation,
    },
    Epsilon {
        source: SourceLocation,
    },
    Dot {
        source: SourceLocation,
    },
    Arrow {
        source: SourceLocation,
    },
    LeftParen {
        source: SourceLocation,
    },
    RightParen {
        source: SourceLocation,
    },
    Var {
        source: SourceLocation,
        attribute: String,
    },
    Assignment {
        source: SourceLocation,
    },
    SemiColon {
        source: SourceLocation,
    },
    EOF {
        source: SourceLocation,
    },
    Integer {
        source: SourceLocation,
        literal: i64,
    },
    String {
        source: SourceLocation,
        literal: String,
    },
}

impl Token {
    pub fn get_source(&self) -> SourceLocation {
        match self {
            Self::EOF { source } => *source,
            Self::Assignment { source } => *source,
            Self::Dot { source } => *source,
            Self::Arrow { source } => *source,
            Self::Import { source } => *source,
            Self::Lambda { source } => *source,
            Self::Phi { source } => *source,
            Self::Psi { source } => *source,
            Self::Iota { source } => *source,
            Self::Omega { source } => *source,
            Self::Rho { source } => *source,
            Self::Tau { source } => *source,
            Self::Xi { source } => *source,
            Self::Eta { source } => *source,
            Self::Delta { source } => *source,
            Self::Epsilon { source } => *source,
            Self::LeftParen { source } => *source,
            Self::RightParen { source } => *source,
            Self::SemiColon { source } => *source,
            Self::Var {
                source,
                attribute: _attribute,
            } => *source,
            Self::Integer {
                source,
                literal: _literal,
            } => *source,
            Self::String {
                source,
                literal: _literal,
            } => *source,
        }
    }
}

pub enum LexErrors {
    InvalidIdentifier(String),
    FailedToProcessLine,
    InvalidModulePointer,
    InvalidIntLiteral,
    InvalidStringLiteral,
}

impl Display for LexErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvalidIdentifier(err) => write!(f, "Invalid identifier name {err}"),
            FailedToProcessLine => write!(f, "Failed to process line"),
            InvalidModulePointer => write!(f, "expected \">\" after \"-\""),
            InvalidIntLiteral => write!(f, "invalid int literal, failed to parse int"),
            InvalidStringLiteral => write!(f, "ibvalid string literal, failed to parse string"),
        }
    }
}
