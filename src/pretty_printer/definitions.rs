use crate::{
    parser::definitions::{
        Atom::{AtomicExpression, Identifier},
        Expressions::{
            self, Abstraction, Application, DeltaAbstraction, EpsilonAbstraction, EtaAbstraction,
            IotaAbstraction, OmegaAbstraction, PhiAbstraction, PsiAbstraction, RhoAbstraction,
            TauAbstraction, XiAbstraction,
        },
        Statemets::{Definition, ImportStatement, StatementExpression},
    },
    visitor::definitons::{Visitable, Visitor},
};

pub struct PrettyPrinter {
    pub print_defintion: bool,
}

impl<'ast> Visitor<'ast, String, ()> for PrettyPrinter {
    // verified this does its work for each statement
    fn visit_program(
        &mut self,
        node: &'ast crate::parser::definitions::ProgramASTNode,
    ) -> Result<String, ()> {
        let mut resultant: String = String::from("\n");
        for i in &node.statements {
            let result = &i.accept(self)?;
            resultant += result;
            if !result.is_empty() {
                resultant += "\n";
            }
        }
        Ok(resultant)
    }

    // just delegation and addition expected
    fn visit_statement(
        &mut self,
        node: &'ast crate::parser::definitions::StatementASTNode,
    ) -> Result<String, ()> {
        let mut resultant: String = String::new();
        match &node.statement {
            Definition(definition) => resultant += &definition.accept(self)?,
            StatementExpression(expression) => resultant += &expression.accept(self)?,
            ImportStatement(import) => resultant += &import.accept(self)?,
        }
        Ok(resultant)
    }

    fn visit_import(
        &mut self,
        node: &'ast crate::parser::definitions::ImportASTNode,
    ) -> Result<String, ()> {
        if self.print_defintion {
            return Ok("".to_string());
        }
        let mut resultant: String = String::new();
        resultant += "Import ";
        resultant += &node.identifier.accept(self)?;
        Ok(resultant)
    }
    // more delegation and addition but it is verified
    fn visit_definition(
        &mut self,
        node: &'ast crate::parser::definitions::DefinitionASTNode,
    ) -> Result<String, ()> {
        if self.print_defintion {
            return Ok("".to_string());
        }
        let mut resultant: String = String::new();
        let expression = &node.expression;
        resultant += &expression.accept(self)?;
        Ok(format!("{} = {}", &node.identifier.name, resultant))
    }

    // still just delegation and addition
    // this is more true since an expression is just a substitute for two kinds of statements
    fn visit_expression(
        &mut self,
        node: &'ast crate::parser::definitions::ExpressionASTNode,
    ) -> Result<String, ()> {
        let resultant = abstraction_expression_helper(&node.expression, self)?;
        Ok(resultant)
    }

    fn visit_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::AbstractionASTNode,
    ) -> Result<String, ()> {
        let resultant = abstraction_expression_helper(node.expression.as_ref(), self)?;
        Ok(format!("λ{}.{resultant}", &node.identifier.name))
    }

    fn visit_phi_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::PhiAbstractionASTNode,
    ) -> Result<String, ()> {
        let resultant = abstraction_expression_helper(node.expression.as_ref(), self)?;
        Ok(format!(
            "φ({}) {}.{resultant}",
            &node.communication_stream_id, &node.identifier.name
        ))
    }

    fn visit_psi_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::PsiAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("ψ({})", &node.communication_stream_id))
    }

    fn visit_tau_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::TauAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("τ({} {})", &node.path, &node.access_mode))
    }

    fn visit_iota_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::IotaAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("ι({})", &node.path))
    }

    fn visit_omega_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::OmegaAbstractionASTNode,
    ) -> Result<String, ()> {
        let resultant = abstraction_expression_helper(node.expression.as_ref(), self)?;
        Ok(format!(
            "ω({} {}) {}. {resultant}",
            &node.path, &node.write_mode, &node.identifier.name
        ))
    }

    fn visit_rho_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::RhoAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("ρ({})", &node.path))
    }

    fn visit_xi_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::XiAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!(
            "ξ({} {} {})",
            &node.resource_id, &node.access_mode, &node.address
        ))
    }

    fn visit_eta_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::EtaAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("η({})", &node.resource_id))
    }

    fn visit_delta_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::DeltaAbstractionASTNode,
    ) -> Result<String, ()> {
        let resultant = abstraction_expression_helper(node.expression.as_ref(), self)?;
        Ok(format!(
            "δ({}) {}. {resultant}",
            &node.resource_id, &node.identifier.name
        ))
    }

    fn visit_epsilon_abstraction(
        &mut self,
        node: &'ast crate::parser::definitions::EpsilonAbstractionASTNode,
    ) -> Result<String, ()> {
        Ok(format!("ε({})", node.resource_id))
    }

    fn visit_application(
        &mut self,
        node: &'ast crate::parser::definitions::ApplicationASTNode,
    ) -> Result<String, ()> {
        let mut resultant = vec![node.left.accept(self)?];

        for item in &node.right {
            resultant.push(item.accept(self)?);
        }

        Ok(resultant.join(" "))
    }

    // visit atomic is also just a simple delegator and adder
    fn visit_atomic(
        &mut self,
        node: &'ast crate::parser::definitions::AtomicASTNode,
    ) -> Result<String, ()> {
        let mut resultant: String = String::new();
        match &node.atom {
            Identifier(identifer) => resultant += &identifer.accept(self)?,
            AtomicExpression(expression) => {
                resultant += &format!("({})", &expression.accept(self)?)
            }
        }
        Ok(resultant)
    }

    fn visit_identifier(
        &mut self,
        node: &'ast crate::parser::definitions::IdentifierASTNode,
    ) -> Result<String, ()> {
        Ok(format!("{}", &node.name))
    }
}

fn abstraction_expression_helper(
    expression: &Expressions,
    node: &mut PrettyPrinter,
) -> Result<String, ()> {
    let resultant = match expression {
        Abstraction(abstraction) => abstraction.accept(node)?,
        Application(application) => application.accept(node)?,
        PhiAbstraction(abstraction) => abstraction.accept(node)?,
        PsiAbstraction(abstraction) => abstraction.accept(node)?,
        TauAbstraction(abstraction) => abstraction.accept(node)?,
        OmegaAbstraction(abstraction) => abstraction.accept(node)?,
        IotaAbstraction(abstraction) => abstraction.accept(node)?,
        RhoAbstraction(abstraction) => abstraction.accept(node)?,
        XiAbstraction(abstraction) => abstraction.accept(node)?,
        EtaAbstraction(abstraction) => abstraction.accept(node)?,
        DeltaAbstraction(abstraction) => abstraction.accept(node)?,
        EpsilonAbstraction(abstraction) => abstraction.accept(node)?,
    };
    Ok(resultant)
}
