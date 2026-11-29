use crate::{
    lexer::definitions::SourceLocation,
    visitor::{self, definitons::Visitable},
};
use std::fmt;

#[derive(Debug)]
pub struct ProgramASTNode {
    pub statements: Vec<StatementASTNode>,
}

#[derive(Debug)]
pub struct StatementASTNode {
    pub statement: Statemets,
}

#[derive(Debug)]
pub enum Statemets {
    Definition(DefinitionASTNode),
    StatementExpression(ExpressionASTNode),
    ImportStatement(ImportASTNode),
}

#[derive(Debug, Clone)]
pub struct ImportASTNode {
    pub identifier: IdentifierASTNode,
}

#[derive(Debug, Clone)]
pub struct DefinitionASTNode {
    pub identifier: IdentifierASTNode,
    pub expression: ExpressionASTNode,
}

#[derive(Debug, Clone)]
pub struct ExpressionASTNode {
    pub expression: Expressions,
}

#[derive(Debug, Clone)]
pub struct IdentifierASTNode {
    pub name: String,
}

#[derive(Debug, Clone)]
pub enum Expressions {
    Abstraction(AbstractionASTNode),
    PhiAbstraction(PhiAbstractionASTNode),
    PsiAbstraction(PsiAbstractionASTNode),
    TauAbstraction(TauAbstractionASTNode),
    OmegaAbstraction(OmegaAbstractionASTNode),
    IotaAbstraction(IotaAbstractionASTNode),
    RhoAbstraction(RhoAbstractionASTNode),
    XiAbstraction(XiAbstractionASTNode),
    EtaAbstraction(EtaAbstractionASTNode),
    DeltaAbstraction(DeltaAbstractionASTNode),
    EpsilonAbstraction(EpsilonAbstractionASTNode),
    Application(ApplicationASTNode),
}

#[derive(Debug, Clone)]
pub struct AbstractionASTNode {
    pub identifier: IdentifierASTNode,
    pub expression: Box<Expressions>,
}

#[derive(Debug, Clone)]
pub struct PhiAbstractionASTNode {
    pub communication_stream_id: i64,
    pub identifier: IdentifierASTNode,
    pub expression: Box<Expressions>,
}

#[derive(Debug, Clone)]
pub struct PsiAbstractionASTNode {
    pub communication_stream_id: i64,
}

#[derive(Debug, Clone)]
pub struct TauAbstractionASTNode {
    pub path: String,
    pub access_mode: String,
}

#[derive(Debug, Clone)]
pub struct IotaAbstractionASTNode {
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct OmegaAbstractionASTNode {
    pub path: String,
    pub write_mode: String,
    pub identifier: IdentifierASTNode,
    pub expression: Box<Expressions>,
}

#[derive(Debug, Clone)]
pub struct RhoAbstractionASTNode {
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct XiAbstractionASTNode {
    pub resource_id: i64,
    pub access_mode: String,
    pub address: String,
}

#[derive(Debug, Clone)]
pub struct EtaAbstractionASTNode {
    pub resource_id: i64,
}

#[derive(Debug, Clone)]
pub struct DeltaAbstractionASTNode {
    pub resource_id: i64,
    pub identifier: IdentifierASTNode,
    pub expression: Box<Expressions>,
}

#[derive(Debug, Clone)]
pub struct EpsilonAbstractionASTNode {
    pub resource_id: i64,
}

#[derive(Debug, Clone)]
pub struct ApplicationASTNode {
    pub left: Box<AtomicASTNode>,
    pub right: Vec<Box<AtomicASTNode>>,
}

#[derive(Debug, Clone)]
pub struct AtomicASTNode {
    pub atom: Atom,
}

#[derive(Debug, Clone)]
pub enum Atom {
    Identifier(IdentifierASTNode),
    AtomicExpression(ExpressionASTNode),
}

pub enum ParserErrors {
    UnexpectedEOFError,
    InvalidStatmentInitalizer { location: SourceLocation },
    InvalidDefinition { location: SourceLocation },
    InvalidExpression { location: SourceLocation },
    InvalidAbstraction { location: SourceLocation },
    InvalidPhiAbstraction { location: SourceLocation },
    InvalidPsiAbstraction { location: SourceLocation },
    InvalidTauAbstraction { location: SourceLocation },
    InvalidOmegaAbstraction { location: SourceLocation },
    InvalidRhoAbstraction { location: SourceLocation },
    InvalidIotaAbstraction { location: SourceLocation },
    InvalidXiAbstraction { location: SourceLocation },
    InvalidEtaAbstraction { location: SourceLocation },
    InvalidDeltaAbstraction { location: SourceLocation },
    InvalidEpsilonAbstraction { location: SourceLocation },
    InvalidAtomic { location: SourceLocation },
    InvalidIdentifier { location: SourceLocation },
    ExpectedDotToken { location: SourceLocation },
    ExpectedSemiColon { location: SourceLocation },
    ExpectedRightParenthesisToken { location: SourceLocation },
    ExpectedLeftParenthesisToken { location: SourceLocation },
    ExpectedAssignmentToken { location: SourceLocation },
    ExpectedIntegerToken { location: SourceLocation },
    ExpectedStringToken { location: SourceLocation },
}

impl fmt::Display for ParserErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParserErrors::UnexpectedEOFError => {
                write!(f, "Unexpected end of file")
            }
            ParserErrors::InvalidStatmentInitalizer { location } => {
                write!(
                    f,
                    "Invalid statement initializer at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidDefinition { location } => {
                write!(
                    f,
                    "Invalid definition at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidIdentifier { location } => {
                write!(
                    f,
                    "Invalid identifier at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidExpression { location } => {
                write!(
                    f,
                    "Invalid expression at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidAbstraction { location } => {
                write!(
                    f,
                    "Invalid abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidPhiAbstraction { location } => {
                write!(
                    f,
                    "Invalid phi abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidPsiAbstraction { location } => {
                write!(
                    f,
                    "Invalid psi abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidTauAbstraction { location } => {
                write!(
                    f,
                    "Invalid tau abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidOmegaAbstraction { location } => {
                write!(
                    f,
                    "Invalid omega abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidIotaAbstraction { location } => {
                write!(
                    f,
                    "Invalid iota abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidRhoAbstraction { location } => {
                write!(
                    f,
                    "Invalid rho abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidXiAbstraction { location } => {
                write!(
                    f,
                    "Invalid xi abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidEtaAbstraction { location } => {
                write!(
                    f,
                    "Invalid eta abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidDeltaAbstraction { location } => {
                write!(
                    f,
                    "Invalid delta abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidEpsilonAbstraction { location } => {
                write!(
                    f,
                    "Invalid epsilon abstraction at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::InvalidAtomic { location } => {
                write!(
                    f,
                    "Invalid atomic expression at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedDotToken { location } => {
                write!(
                    f,
                    "Expected '.' at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedSemiColon { location } => {
                write!(
                    f,
                    "Expected ';' at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedRightParenthesisToken { location } => {
                write!(
                    f,
                    "Expected ')' at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedLeftParenthesisToken { location } => {
                write!(
                    f,
                    "Expected ')' at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedAssignmentToken { location } => {
                write!(
                    f,
                    "Expected '=' at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedIntegerToken { location } => {
                write!(
                    f,
                    "Expected an integer at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
            ParserErrors::ExpectedStringToken { location } => {
                write!(
                    f,
                    "Expected an String at line {}, column {}",
                    location.get_line() + 1,
                    location.get_columm() + 1
                )
            }
        }
    }
}

impl<'ast> Visitable<'ast> for ProgramASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_program(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_program(self)
    }
}

impl<'ast> Visitable<'ast> for StatementASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_statement(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_statement(self)
    }
}

impl<'ast> Visitable<'ast> for DefinitionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_definition(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_definition(self)
    }
}

impl<'ast> Visitable<'ast> for ImportASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_import(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_import(self)
    }
}

impl<'ast> Visitable<'ast> for IdentifierASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_identifier(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_identifier(self)
    }
}

impl<'ast> Visitable<'ast> for ExpressionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_expression(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_expression(self)
    }
}

impl<'ast> Visitable<'ast> for AbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for PhiAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_phi_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_phi_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for PsiAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: crate::visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_psi_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_psi_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for ApplicationASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_application(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_application(self)
    }
}

impl<'ast> Visitable<'ast> for AtomicASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_atomic(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_atomic(self)
    }
}

impl<'ast> Visitable<'ast> for TauAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_tau_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_tau_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for OmegaAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_omega_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_omega_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for IotaAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_iota_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_iota_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for RhoAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_rho_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_rho_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for XiAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_xi_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_xi_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for EtaAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_eta_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_eta_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for DeltaAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_delta_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_delta_abstraction(self)
    }
}

impl<'ast> Visitable<'ast> for EpsilonAbstractionASTNode {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::Visitor<'ast, R, E>,
    {
        visitor.visit_epsilon_abstraction(self)
    }

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: visitor::definitons::MutableVisitor<'ast, R, E>,
    {
        visitor.visit_epsilon_abstraction(self)
    }
}
