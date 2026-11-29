use crate::parser::definitions::{
    AbstractionASTNode, ApplicationASTNode, AtomicASTNode, DefinitionASTNode,
    DeltaAbstractionASTNode, EpsilonAbstractionASTNode, EtaAbstractionASTNode, ExpressionASTNode,
    IdentifierASTNode, ImportASTNode, IotaAbstractionASTNode, OmegaAbstractionASTNode,
    PhiAbstractionASTNode, ProgramASTNode, PsiAbstractionASTNode, RhoAbstractionASTNode,
    StatementASTNode, TauAbstractionASTNode, XiAbstractionASTNode,
};

pub trait Visitor<'ast, R, E> {
    fn visit_program(&mut self, node: &'ast ProgramASTNode) -> Result<R, E>;
    fn visit_statement(&mut self, node: &'ast StatementASTNode) -> Result<R, E>;
    fn visit_expression(&mut self, node: &'ast ExpressionASTNode) -> Result<R, E>;
    fn visit_definition(&mut self, node: &'ast DefinitionASTNode) -> Result<R, E>;
    fn visit_import(&mut self, node: &'ast ImportASTNode) -> Result<R, E>;
    fn visit_abstraction(&mut self, node: &'ast AbstractionASTNode) -> Result<R, E>;
    fn visit_phi_abstraction(&mut self, node: &'ast PhiAbstractionASTNode) -> Result<R, E>;
    fn visit_psi_abstraction(&mut self, node: &'ast PsiAbstractionASTNode) -> Result<R, E>;
    fn visit_tau_abstraction(&mut self, node: &'ast TauAbstractionASTNode) -> Result<R, E>;
    fn visit_rho_abstraction(&mut self, node: &'ast RhoAbstractionASTNode) -> Result<R, E>;
    fn visit_omega_abstraction(&mut self, node: &'ast OmegaAbstractionASTNode) -> Result<R, E>;
    fn visit_iota_abstraction(&mut self, node: &'ast IotaAbstractionASTNode) -> Result<R, E>;
    fn visit_xi_abstraction(&mut self, node: &'ast XiAbstractionASTNode) -> Result<R, E>;
    fn visit_eta_abstraction(&mut self, node: &'ast EtaAbstractionASTNode) -> Result<R, E>;
    fn visit_delta_abstraction(&mut self, node: &'ast DeltaAbstractionASTNode) -> Result<R, E>;
    fn visit_epsilon_abstraction(&mut self, node: &'ast EpsilonAbstractionASTNode) -> Result<R, E>;
    fn visit_application(&mut self, node: &'ast ApplicationASTNode) -> Result<R, E>;
    fn visit_identifier(&mut self, node: &'ast IdentifierASTNode) -> Result<R, E>;
    fn visit_atomic(&mut self, node: &'ast AtomicASTNode) -> Result<R, E>;
}

pub trait MutableVisitor<'ast, R, E> {
    fn visit_program(&mut self, node: &'ast mut ProgramASTNode) -> Result<R, E>;
    fn visit_statement(&mut self, node: &'ast mut StatementASTNode) -> Result<R, E>;
    fn visit_expression(&mut self, node: &'ast mut ExpressionASTNode) -> Result<R, E>;
    fn visit_definition(&mut self, node: &'ast mut DefinitionASTNode) -> Result<R, E>;
    fn visit_import(&mut self, node: &'ast mut ImportASTNode) -> Result<R, E>;
    fn visit_abstraction(&mut self, node: &'ast mut AbstractionASTNode) -> Result<R, E>;
    fn visit_phi_abstraction(&mut self, node: &'ast mut PhiAbstractionASTNode) -> Result<R, E>;
    fn visit_psi_abstraction(&mut self, node: &'ast mut PsiAbstractionASTNode) -> Result<R, E>;
    fn visit_tau_abstraction(&mut self, node: &'ast mut TauAbstractionASTNode) -> Result<R, E>;
    fn visit_rho_abstraction(&mut self, node: &'ast mut RhoAbstractionASTNode) -> Result<R, E>;
    fn visit_omega_abstraction(&mut self, node: &'ast mut OmegaAbstractionASTNode) -> Result<R, E>;
    fn visit_iota_abstraction(&mut self, node: &'ast mut IotaAbstractionASTNode) -> Result<R, E>;
    fn visit_xi_abstraction(&mut self, node: &'ast mut XiAbstractionASTNode) -> Result<R, E>;
    fn visit_eta_abstraction(&mut self, node: &'ast mut EtaAbstractionASTNode) -> Result<R, E>;
    fn visit_delta_abstraction(&mut self, node: &'ast mut DeltaAbstractionASTNode) -> Result<R, E>;
    fn visit_epsilon_abstraction(
        &mut self,
        node: &'ast mut EpsilonAbstractionASTNode,
    ) -> Result<R, E>;
    fn visit_application(&mut self, node: &'ast mut ApplicationASTNode) -> Result<R, E>;
    fn visit_identifier(&mut self, node: &'ast mut IdentifierASTNode) -> Result<R, E>;
    fn visit_atomic(&mut self, node: &'ast mut AtomicASTNode) -> Result<R, E>;
}

pub trait Visitable<'ast> {
    fn accept<V, R, E>(&'ast self, visitor: &mut V) -> Result<R, E>
    where
        V: Visitor<'ast, R, E>;

    fn accept_mut<V, R, E>(&'ast mut self, visitor: &mut V) -> Result<R, E>
    where
        V: MutableVisitor<'ast, R, E>;
}
