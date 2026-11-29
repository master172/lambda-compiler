use crate::{
    parser::definitions::{
        AtomicASTNode, DeltaAbstractionASTNode, EpsilonAbstractionASTNode, EtaAbstractionASTNode,
        IotaAbstractionASTNode, OmegaAbstractionASTNode, PhiAbstractionASTNode,
        PsiAbstractionASTNode, RhoAbstractionASTNode, TauAbstractionASTNode, XiAbstractionASTNode,
    },
    pretty_printer::definitions::PrettyPrinter,
    runtime::definitions::{InputReducable, PhiValid, RuntimeErrors},
    visitor::definitons::Visitor,
};

impl PhiValid for PhiAbstractionASTNode {
    fn phi_string(&self) -> Result<String, RuntimeErrors> {
        let mut pretty_printer: PrettyPrinter = PrettyPrinter {
            print_defintion: false,
        };
        let resultant = pretty_printer
            .visit_phi_abstraction(self)
            .map_err(|_| RuntimeErrors::FailedAbstractionPrint);
        resultant
    }
}

// this maybe the only one required for all i know among Phi Valid
impl PhiValid for Box<AtomicASTNode> {
    fn phi_string(&self) -> Result<String, RuntimeErrors> {
        let mut pretty_printer: PrettyPrinter = PrettyPrinter {
            print_defintion: false,
        };
        let resultant = pretty_printer
            .visit_atomic(self)
            .map_err(|_| RuntimeErrors::FailedAbstractionPrint);
        resultant
    }
}

impl PhiValid for OmegaAbstractionASTNode {
    fn phi_string(&self) -> Result<String, RuntimeErrors> {
        let mut pretty_printer: PrettyPrinter = PrettyPrinter {
            print_defintion: false,
        };
        let resultant = pretty_printer
            .visit_omega_abstraction(self)
            .map_err(|_| RuntimeErrors::FailedAbstractionPrint);
        resultant
    }
}

impl PhiValid for DeltaAbstractionASTNode {
    fn phi_string(&self) -> Result<String, RuntimeErrors> {
        let mut pretty_printer: PrettyPrinter = PrettyPrinter {
            print_defintion: false,
        };
        let resultant = pretty_printer
            .visit_delta_abstraction(self)
            .map_err(|_| RuntimeErrors::FailedAbstractionPrint);
        resultant
    }
}

impl InputReducable for PsiAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.psi(self.communication_stream_id)
    }
}

impl InputReducable for TauAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.tau(&self.path, &self.access_mode)
    }
}

impl InputReducable for IotaAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.iota(&self.path)
    }
}

impl InputReducable for RhoAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.rho(&self.path)
    }
}

impl InputReducable for XiAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.xi(self.resource_id, &self.access_mode, &self.address)
    }
}

impl InputReducable for EtaAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.eta(self.resource_id)
    }
}

impl InputReducable for EpsilonAbstractionASTNode {
    fn input_reduce<R: super::definitions::Runtime>(
        &self,
        runtime: &mut R,
    ) -> Result<crate::parser::definitions::ExpressionASTNode, RuntimeErrors> {
        runtime.epsilon(self.resource_id)
    }
}
