use crate::{
    parser::definitions::{
        Atom::{AtomicExpression, Identifier},
        Expressions::{
            self, Abstraction, Application, DeltaAbstraction, EpsilonAbstraction, EtaAbstraction,
            IotaAbstraction, OmegaAbstraction, PhiAbstraction, PsiAbstraction, RhoAbstraction,
            TauAbstraction, XiAbstraction,
        },
        ProgramASTNode,
        Statemets::{Definition, ImportStatement, StatementExpression},
    },
    semantic_analyser::{
        canonizer::definitions::CanoniclaizationContext,
        definitions::{
            SemanticErrors::{self, ModuleNotFound},
            SemanticStore,
        },
    },
    visitor::definitons::{MutableVisitor, Visitable},
};

pub mod definitions;

pub struct Canonicalizer {
    context: CanoniclaizationContext,
    bound_variables: Vec<String>,
    current_module: Option<String>,
}

impl Canonicalizer {
    pub fn new(context: CanoniclaizationContext) -> Self {
        Self {
            context,
            bound_variables: Vec::new(),
            current_module: None,
        }
    }

    pub fn canonicalize(
        &mut self,
        store: &mut SemanticStore,
        program: &mut ProgramASTNode,
    ) -> Result<(), SemanticErrors> {
        let modules: Vec<String> = store.modules.keys().cloned().collect();
        for module in modules {
            self.current_module = Some(module.clone());

            let table = store
                .modules
                .get_mut(&module)
                .ok_or_else(|| ModuleNotFound(module.clone()))?;

            for definition in table.definitions.values_mut() {
                definition.accept_mut(self)?;
            }
        }
        // Canonicalize global definitions
        self.current_module = None;

        for definition in store.global.definitions.values_mut() {
            definition.accept_mut(self)?;
        }

        // Canonicalize source program
        program.accept_mut(self)?;

        Ok(())
    }
}

impl<'ast> MutableVisitor<'ast, (), SemanticErrors> for Canonicalizer {
    fn visit_program(&mut self, node: &'ast mut ProgramASTNode) -> Result<(), SemanticErrors> {
        for statement in node.statements.iter_mut() {
            statement.accept_mut(self)?;
        }
        Ok(())
    }
    fn visit_statement(
        &mut self,
        node: &'ast mut crate::parser::definitions::StatementASTNode,
    ) -> Result<(), SemanticErrors> {
        match &mut node.statement {
            Definition(definition) => definition.accept_mut(self)?,
            StatementExpression(expression) => expression.accept_mut(self)?,
            ImportStatement(import) => import.accept_mut(self)?,
        }

        Ok(())
    }

    fn visit_import(
        &mut self,
        _node: &'ast mut crate::parser::definitions::ImportASTNode,
    ) -> Result<(), SemanticErrors> {
        Ok(())
    }

    fn visit_definition(
        &mut self,
        node: &'ast mut crate::parser::definitions::DefinitionASTNode,
    ) -> Result<(), SemanticErrors> {
        node.expression.accept_mut(self)
    }

    fn visit_expression(
        &mut self,
        node: &'ast mut crate::parser::definitions::ExpressionASTNode,
    ) -> Result<(), SemanticErrors> {
        let result = canonizer_expression_helper(&mut node.expression, self);
        result
    }

    fn visit_abstraction(
        &mut self,
        node: &'ast mut crate::parser::definitions::AbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        self.bound_variables.push(node.identifier.name.clone());

        let result = canonizer_expression_helper(node.expression.as_mut(), self);

        self.bound_variables.pop();
        result
    }

    fn visit_phi_abstraction(
        &mut self,
        node: &'ast mut crate::parser::definitions::PhiAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        self.bound_variables.push(node.identifier.name.clone());

        let result = canonizer_expression_helper(node.expression.as_mut(), self);

        self.bound_variables.pop();
        result
    }

    fn visit_psi_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::PsiAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // evaluated at runtime no meaning trying to semantic analyze it during intial pass
        // the actual abstraction will be semantically analyzed later
        // and since only regular lmabda's are allowed the existing semantic table is fine to use
        Ok(())
    }

    fn visit_tau_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::TauAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // same as input evaluated at runtime, since it can only evaluate to either lambda true or lambda false
        // no need to canonine it
        Ok(())
    }

    fn visit_iota_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::IotaAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // same as tau but for file closing instead no need for canonization
        Ok(())
    }

    fn visit_rho_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::RhoAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // this is for file reading, canonization should happen at runtime not here
        Ok(())
    }

    fn visit_omega_abstraction(
        &mut self,
        node: &'ast mut crate::parser::definitions::OmegaAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // unlike all other file abstractions this one has an identifier and an expression
        // so it follows regular abstraction rules
        self.bound_variables.push(node.identifier.name.clone());

        let result = canonizer_expression_helper(node.expression.as_mut(), self);

        self.bound_variables.pop();
        result
    }

    fn visit_xi_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::XiAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // same as all input abstractions
        Ok(())
    }

    fn visit_eta_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::EtaAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        Ok(())
    }

    fn visit_epsilon_abstraction(
        &mut self,
        _node: &'ast mut crate::parser::definitions::EpsilonAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        Ok(())
    }

    fn visit_delta_abstraction(
        &mut self,
        node: &'ast mut crate::parser::definitions::DeltaAbstractionASTNode,
    ) -> Result<(), SemanticErrors> {
        // unlike all other network abstractions this one has an identifier and an expression
        // so it follows regular abstraction rules
        self.bound_variables.push(node.identifier.name.clone());

        let result = canonizer_expression_helper(node.expression.as_mut(), self);

        self.bound_variables.pop();
        result
    }

    fn visit_application(
        &mut self,
        node: &'ast mut crate::parser::definitions::ApplicationASTNode,
    ) -> Result<(), SemanticErrors> {
        node.left.accept_mut(self)?;

        for atom in node.right.iter_mut() {
            atom.accept_mut(self)?;
        }
        Ok(())
    }

    fn visit_atomic(
        &mut self,
        node: &'ast mut crate::parser::definitions::AtomicASTNode,
    ) -> Result<(), SemanticErrors> {
        match &mut node.atom {
            Identifier(identifier) => identifier.accept_mut(self)?,
            AtomicExpression(expression) => expression.accept_mut(self)?,
        }

        Ok(())
    }

    fn visit_identifier(
        &mut self,
        node: &'ast mut crate::parser::definitions::IdentifierASTNode,
    ) -> Result<(), SemanticErrors> {
        // Bound variables are never canonicalized
        if self.bound_variables.contains(&node.name) {
            return Ok(());
        }
        // Resolve the identifier using the current module's scope
        if let Some(canonical_name) = self
            .context
            .resolve_identifier(&node.name, self.current_module.as_deref())
        {
            node.name = canonical_name;
        }

        // Unresolved identifiers are left unchanged.
        // Semantic analysis has already validated them.
        Ok(())
    }
}

fn canonizer_expression_helper(
    expression: &mut Expressions,
    canonicalizer: &mut Canonicalizer,
) -> Result<(), SemanticErrors> {
    let result = match expression {
        Abstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        Application(application) => application.accept_mut(canonicalizer),
        PhiAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        PsiAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        TauAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        RhoAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        IotaAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        OmegaAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        XiAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        EtaAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        DeltaAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
        EpsilonAbstraction(abstraction) => abstraction.accept_mut(canonicalizer),
    };
    result
}
