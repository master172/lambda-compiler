use crate::{
    lexer::definitions::Token::{
        self, Arrow, Assignment, Delta, EOF, Epsilon, Eta, Import, Integer, Iota, Lambda,
        LeftParen, Omega, Phi, Psi, Rho, RightParen, SemiColon, Tau, Var, Xi,
    },
    parser::{
        definitions::{
            AbstractionASTNode, ApplicationASTNode, Atom, AtomicASTNode, DefinitionASTNode,
            DeltaAbstractionASTNode, EpsilonAbstractionASTNode, EtaAbstractionASTNode,
            ExpressionASTNode, IdentifierASTNode, ImportASTNode, IotaAbstractionASTNode,
            OmegaAbstractionASTNode,
            ParserErrors::{
                self, ExpectedAssignmentToken, ExpectedDotToken, ExpectedIntegerToken,
                ExpectedLeftParenthesisToken, ExpectedRightParenthesisToken, ExpectedSemiColon,
                ExpectedStringToken, InvalidAbstraction, InvalidAtomic, InvalidDefinition,
                InvalidDeltaAbstraction, InvalidEpsilonAbstraction, InvalidEtaAbstraction,
                InvalidExpression, InvalidIdentifier, InvalidIotaAbstraction,
                InvalidOmegaAbstraction, InvalidPhiAbstraction, InvalidPsiAbstraction,
                InvalidRhoAbstraction, InvalidStatmentInitalizer, InvalidTauAbstraction,
                InvalidXiAbstraction, UnexpectedEOFError,
            },
            PhiAbstractionASTNode, ProgramASTNode, PsiAbstractionASTNode, RhoAbstractionASTNode,
            StatementASTNode,
            Statemets::{Definition, ImportStatement, StatementExpression},
            TauAbstractionASTNode, XiAbstractionASTNode,
        },
        state::ParserState,
    },
};

pub mod definitions;
pub mod runtime_abstractions;
mod state;

pub fn parse(tokens: Vec<Token>) -> Result<ProgramASTNode, ParserErrors> {
    let mut state: ParserState = ParserState::new(tokens);
    let node = match parse_program_node(&mut state)? {
        Some(val) => val,
        None => return Err(ParserErrors::UnexpectedEOFError),
    };
    return Ok(node);
}

fn parse_program_node(state: &mut ParserState) -> Result<Option<ProgramASTNode>, ParserErrors> {
    let mut program = ProgramASTNode { statements: vec![] };
    while let Some(statment) = parse_statement_node(state)? {
        program.statements.push(statment);
    }

    return Ok(Some(program));
}

fn parse_statement_node(state: &mut ParserState) -> Result<Option<StatementASTNode>, ParserErrors> {
    let token = state.peek();
    //eof reached stop parsing
    let token = match token {
        Some(val) => val,
        None => return Ok(None),
    };
    let statement = match token {
        EOF { .. } => {
            state.advance();
            return Ok(None);
        }
        Lambda { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Psi { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Phi { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Tau { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Omega { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Iota { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Rho { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Xi { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Eta { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Delta { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Epsilon { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Var { .. } => match state.peek_n(1) {
            Some(Assignment { .. }) => {
                let definition: DefinitionASTNode = parse_defintion_node(state)?;
                let statement: StatementASTNode = StatementASTNode {
                    statement: Definition(definition),
                };
                statement
            }
            _ => {
                let expression: ExpressionASTNode = parse_expression_node(state)?;
                let statement: StatementASTNode = StatementASTNode {
                    statement: StatementExpression(expression),
                };
                statement
            }
        },
        LeftParen { .. } => {
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: StatementExpression(expression),
            };
            statement
        }
        Import { .. } => {
            let import: ImportASTNode = parse_import_node(state)?;
            let statement: StatementASTNode = StatementASTNode {
                statement: ImportStatement(import),
            };
            statement
        }
        other => {
            return Err(InvalidStatmentInitalizer {
                location: other.get_source(),
            });
        }
    };

    //check for ending with semi colon
    let semi_colon = state.advance();
    match semi_colon {
        Some(SemiColon { .. }) => {}
        Some(val) => {
            return Err(ExpectedSemiColon {
                location: val.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    Ok(Some(statement))
}

fn parse_import_node(state: &mut ParserState) -> Result<ImportASTNode, ParserErrors> {
    let import = state.advance();
    match import {
        Some(Import { .. }) => {}
        Some(token) => {
            return Err(InvalidDefinition {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    }
    let identifier = parse_identifier_node(state)?;
    let import: ImportASTNode = ImportASTNode { identifier };
    Ok(import)
}

fn parse_defintion_node(state: &mut ParserState) -> Result<DefinitionASTNode, ParserErrors> {
    let identifier = parse_definition_identifier_node(state)?;
    let assignment = state.advance();
    match assignment {
        Some(Assignment { .. }) => {}
        Some(token) => {
            return Err(ExpectedAssignmentToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let expression: ExpressionASTNode = parse_expression_node(state)?;
    let defenition: DefinitionASTNode = DefinitionASTNode {
        identifier: identifier,
        expression,
    };
    Ok(defenition)
}

fn parse_expression_node(state: &mut ParserState) -> Result<ExpressionASTNode, ParserErrors> {
    let distinguishing_token = state.peek();
    let expression_ast_node = match distinguishing_token {
        Some(Lambda { .. }) => {
            let abstraction: AbstractionASTNode = parse_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::Abstraction(abstraction),
            };
            expression
        }
        Some(Phi { .. }) => {
            let abstraction: PhiAbstractionASTNode = parse_phi_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::PhiAbstraction(abstraction),
            };
            expression
        }
        Some(Psi { .. }) => {
            let abstraction: PsiAbstractionASTNode = parse_psi_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::PsiAbstraction(abstraction),
            };
            expression
        }
        Some(Tau { .. }) => {
            let abstraction: TauAbstractionASTNode = parse_tau_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::TauAbstraction(abstraction),
            };
            expression
        }
        Some(Rho { .. }) => {
            let abstraction: RhoAbstractionASTNode = parse_rho_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::RhoAbstraction(abstraction),
            };
            expression
        }
        Some(Omega { .. }) => {
            let abstraction: OmegaAbstractionASTNode = parse_omega_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::OmegaAbstraction(abstraction),
            };
            expression
        }
        Some(Iota { .. }) => {
            let abstraction: IotaAbstractionASTNode = parse_iota_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::IotaAbstraction(abstraction),
            };
            expression
        }
        Some(Xi { .. }) => {
            let abstraction: XiAbstractionASTNode = parse_xi_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::XiAbstraction(abstraction),
            };
            expression
        }
        Some(Eta { .. }) => {
            let abstraction: EtaAbstractionASTNode = parse_eta_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::EtaAbstraction(abstraction),
            };
            expression
        }
        Some(Delta { .. }) => {
            let abstraction: DeltaAbstractionASTNode = parse_delta_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::DeltaAbstraction(abstraction),
            };
            expression
        }
        Some(Epsilon { .. }) => {
            let abstraction: EpsilonAbstractionASTNode = parse_epsilon_abstraction_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::EpsilonAbstraction(abstraction),
            };
            expression
        }
        Some(Var { .. }) | Some(LeftParen { .. }) => {
            let application: ApplicationASTNode = parse_application_node(state)?;
            let expression: ExpressionASTNode = ExpressionASTNode {
                expression: definitions::Expressions::Application(application),
            };
            expression
        }
        Some(token) => {
            return Err(InvalidExpression {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    Ok(expression_ast_node)
}

fn parse_tau_abstraction_node(
    state: &mut ParserState,
) -> Result<TauAbstractionASTNode, ParserErrors> {
    let tau_token = state.advance();
    // technicaly a redundant check but why not
    match tau_token {
        Some(Tau { .. }) => {}
        Some(token) => {
            return Err(InvalidTauAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of string literal
    let path = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let mode = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: TauAbstractionASTNode = TauAbstractionASTNode {
        path,
        access_mode: mode,
    };
    Ok(abstraction)
}

fn parse_iota_abstraction_node(
    state: &mut ParserState,
) -> Result<IotaAbstractionASTNode, ParserErrors> {
    let iota_token = state.advance();
    // technicaly a redundant check but why not
    match iota_token {
        Some(Iota { .. }) => {}
        Some(token) => {
            return Err(InvalidIotaAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of string literal
    let literal = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: IotaAbstractionASTNode = IotaAbstractionASTNode { path: literal };

    Ok(abstraction)
}

fn parse_omega_abstraction_node(
    state: &mut ParserState,
) -> Result<OmegaAbstractionASTNode, ParserErrors> {
    let omega_token = state.advance();
    // technicaly a redundant check but why not
    match omega_token {
        Some(Omega { .. }) => {}
        Some(token) => {
            return Err(InvalidOmegaAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of string literal
    let path = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let mode = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse identifier and make the remaining of the phi abstraction
    let identifier = parse_identifier_node(state)?;
    let dot = state.advance();
    match dot {
        Some(Token::Dot { .. }) => {}
        Some(token) => {
            return Err(ExpectedDotToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let expression: ExpressionASTNode = parse_expression_node(state)?;
    let expression = expression.expression;
    let abstraction: OmegaAbstractionASTNode = OmegaAbstractionASTNode {
        path,
        write_mode: mode,
        identifier,
        expression: Box::new(expression),
    };
    Ok(abstraction)
}

fn parse_rho_abstraction_node(
    state: &mut ParserState,
) -> Result<RhoAbstractionASTNode, ParserErrors> {
    let rho_token = state.advance();
    // technicaly a redundant check but why not
    match rho_token {
        Some(Rho { .. }) => {}
        Some(token) => {
            return Err(InvalidRhoAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of string literal
    let literal = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: RhoAbstractionASTNode = RhoAbstractionASTNode { path: literal };

    Ok(abstraction)
}

fn parse_xi_abstraction_node(
    state: &mut ParserState,
) -> Result<XiAbstractionASTNode, ParserErrors> {
    let xi_token = state.advance();
    // technicaly a redundant check but why not
    match xi_token {
        Some(Xi { .. }) => {}
        Some(token) => {
            return Err(InvalidXiAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of id, mode, and address
    let id = match state.advance() {
        Some(Token::Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedIntegerToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let mode = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let address = match state.advance() {
        Some(Token::String {
            source: _source,
            literal,
        }) => literal.clone(),
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: XiAbstractionASTNode = XiAbstractionASTNode {
        resource_id: id,
        access_mode: mode,
        address,
    };

    Ok(abstraction)
}

fn parse_eta_abstraction_node(
    state: &mut ParserState,
) -> Result<EtaAbstractionASTNode, ParserErrors> {
    let eta_token = state.advance();
    // technicaly a redundant check but why not
    match eta_token {
        Some(Eta { .. }) => {}
        Some(token) => {
            return Err(InvalidEtaAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of integer literal
    let literal = match state.advance() {
        Some(Token::Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: EtaAbstractionASTNode = EtaAbstractionASTNode {
        resource_id: literal,
    };

    Ok(abstraction)
}

fn parse_delta_abstraction_node(
    state: &mut ParserState,
) -> Result<DeltaAbstractionASTNode, ParserErrors> {
    let delta_token = state.advance();
    // technicaly a redundant check but why not
    match delta_token {
        Some(Delta { .. }) => {}
        Some(token) => {
            return Err(InvalidDeltaAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of integer literal
    let literal = match state.advance() {
        Some(Token::Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse identifier and make the remaining of the phi abstraction
    let identifier = parse_identifier_node(state)?;
    let dot = state.advance();
    match dot {
        Some(Token::Dot { .. }) => {}
        Some(token) => {
            return Err(ExpectedDotToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let expression: ExpressionASTNode = parse_expression_node(state)?;
    let expression = expression.expression;
    let abstraction: DeltaAbstractionASTNode = DeltaAbstractionASTNode {
        resource_id: literal,
        identifier,
        expression: Box::new(expression),
    };
    Ok(abstraction)
}

fn parse_epsilon_abstraction_node(
    state: &mut ParserState,
) -> Result<EpsilonAbstractionASTNode, ParserErrors> {
    let epsilon_token = state.advance();
    // technicaly a redundant check but why not
    match epsilon_token {
        Some(Epsilon { .. }) => {}
        Some(token) => {
            return Err(InvalidEpsilonAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of integer literal
    let literal = match state.advance() {
        Some(Token::Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedStringToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: EpsilonAbstractionASTNode = EpsilonAbstractionASTNode {
        resource_id: literal,
    };

    Ok(abstraction)
}

fn parse_phi_abstraction_node(
    state: &mut ParserState,
) -> Result<PhiAbstractionASTNode, ParserErrors> {
    let phi_token = state.advance();
    // technicaly a redundant check but why not
    match phi_token {
        Some(Phi { .. }) => {}
        Some(token) => {
            return Err(InvalidPhiAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of integer literal
    let literal = match state.advance() {
        Some(Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedIntegerToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse identifier and make the remaining of the phi abstraction
    let identifier = parse_identifier_node(state)?;
    let dot = state.advance();
    match dot {
        Some(Token::Dot { .. }) => {}
        Some(token) => {
            return Err(ExpectedDotToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let expression: ExpressionASTNode = parse_expression_node(state)?;
    let expression = expression.expression;
    let abstraction: PhiAbstractionASTNode = PhiAbstractionASTNode {
        communication_stream_id: literal,
        identifier,
        expression: Box::new(expression),
    };
    Ok(abstraction)
}

fn parse_psi_abstraction_node(
    state: &mut ParserState,
) -> Result<PsiAbstractionASTNode, ParserErrors> {
    let psi_token = state.advance();
    // technicaly a redundant check but why not
    match psi_token {
        Some(Psi { .. }) => {}
        Some(token) => {
            return Err(InvalidPsiAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // see if the left bracket exists
    let left_bracket = state.advance();
    match left_bracket {
        Some(LeftParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedLeftParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // parse and verify existence of integer literal
    let literal = match state.advance() {
        Some(Integer {
            source: _source,
            literal,
        }) => *literal,
        Some(token) => {
            return Err(ExpectedIntegerToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    // make sure right bracket exists
    let right_bracket = state.advance();
    match right_bracket {
        Some(RightParen { .. }) => {}
        Some(token) => {
            return Err(ExpectedRightParenthesisToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let abstraction: PsiAbstractionASTNode = PsiAbstractionASTNode {
        communication_stream_id: literal,
    };
    Ok(abstraction)
}

fn parse_abstraction_node(state: &mut ParserState) -> Result<AbstractionASTNode, ParserErrors> {
    let lambda_token = state.advance();
    match lambda_token {
        Some(Lambda { .. }) => {}
        Some(token) => {
            return Err(InvalidAbstraction {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let identifier = parse_identifier_node(state)?;
    let dot = state.advance();
    match dot {
        Some(Token::Dot { .. }) => {}
        Some(token) => {
            return Err(ExpectedDotToken {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };
    let expression: ExpressionASTNode = parse_expression_node(state)?;
    let expression = expression.expression;
    let abstraction: AbstractionASTNode = AbstractionASTNode {
        identifier,
        expression: Box::new(expression),
    };
    Ok(abstraction)
}

fn parse_application_node(state: &mut ParserState) -> Result<ApplicationASTNode, ParserErrors> {
    let left = parse_atomic_node(state)?;
    let mut application: ApplicationASTNode = ApplicationASTNode {
        left: Box::new(left),
        right: vec![],
    };
    while let Some(token) = state.peek() {
        match token {
            Var { .. } | LeftParen { .. } => {
                let right = parse_atomic_node(state)?;
                application.right.push(Box::new(right));
            }
            _ => break,
        };
    }

    Ok(application)
}

fn parse_atomic_node(state: &mut ParserState) -> Result<AtomicASTNode, ParserErrors> {
    let atomic = state.peek();
    let atomic = match atomic {
        Some(Var { .. }) => {
            let identifier: IdentifierASTNode = parse_identifier_node(state)?;
            let atomic: AtomicASTNode = AtomicASTNode {
                atom: Atom::Identifier(identifier),
            };
            atomic
        }
        Some(LeftParen { .. }) => {
            state.advance();
            let expression: ExpressionASTNode = parse_expression_node(state)?;
            let atomic: AtomicASTNode = AtomicASTNode {
                atom: Atom::AtomicExpression(expression),
            };
            //consuming the right parenthesis
            let right_paren = state.advance();
            match right_paren {
                Some(RightParen { .. }) => {}
                Some(token) => {
                    return Err(ExpectedRightParenthesisToken {
                        location: token.get_source(),
                    });
                }
                None => return Err(UnexpectedEOFError),
            };
            atomic
        }
        Some(token) => {
            return Err(InvalidAtomic {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };

    Ok(atomic)
}

fn parse_identifier_node(state: &mut ParserState) -> Result<IdentifierASTNode, ParserErrors> {
    let mut identifier: IdentifierASTNode = IdentifierASTNode {
        name: String::new(),
    };
    let current = state.advance();
    match current {
        Some(Var {
            source: _source,
            attribute,
        }) => identifier.name += attribute,
        Some(token) => {
            return Err(InvalidIdentifier {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };

    while let Some(Arrow { .. }) = state.peek() {
        state.advance();
        identifier.name += "->";
        let current = state.advance();
        match current {
            Some(Var {
                source: _source,
                attribute,
            }) => identifier.name += attribute,
            Some(token) => {
                identifier.name += "->";
                return Err(InvalidIdentifier {
                    location: token.get_source(),
                });
            }
            None => return Err(UnexpectedEOFError),
        };
    }

    Ok(identifier)
}

fn parse_definition_identifier_node(
    state: &mut ParserState,
) -> Result<IdentifierASTNode, ParserErrors> {
    let mut identifier: IdentifierASTNode = IdentifierASTNode {
        name: String::new(),
    };
    let current = state.advance();
    match current {
        Some(Var {
            source: _source,
            attribute,
        }) => identifier.name += attribute,
        Some(token) => {
            return Err(InvalidIdentifier {
                location: token.get_source(),
            });
        }
        None => return Err(UnexpectedEOFError),
    };

    if let Some(Arrow { source }) = state.peek() {
        return Err(InvalidIdentifier { location: *source });
    }

    Ok(identifier)
}
