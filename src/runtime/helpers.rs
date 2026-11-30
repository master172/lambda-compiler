use crate::{
    parser::definitions::{
        AbstractionASTNode, ApplicationASTNode,
        Atom::{self},
        AtomicASTNode, ExpressionASTNode,
        Expressions::{self},
        IdentifierASTNode,
    },
    runtime::definitions::{
        LambdaFileAccessModes, OpenMode,
        RuntimeErrors::{self, UnknownOpenMode},
        WriteMode,
    },
};

pub fn true_expression() -> ExpressionASTNode {
    ExpressionASTNode {
        expression: Expressions::Abstraction(AbstractionASTNode {
            identifier: IdentifierASTNode {
                name: "x".to_string(),
            },
            expression: Box::new(Expressions::Abstraction(AbstractionASTNode {
                identifier: IdentifierASTNode {
                    name: "y".to_string(),
                },
                expression: Box::new(Expressions::Application(ApplicationASTNode {
                    left: Box::new(AtomicASTNode {
                        atom: Atom::Identifier(IdentifierASTNode {
                            name: "x".to_string(),
                        }),
                    }),
                    right: vec![],
                })),
            })),
        }),
    }
}

pub fn false_expression() -> ExpressionASTNode {
    ExpressionASTNode {
        expression: Expressions::Abstraction(AbstractionASTNode {
            identifier: IdentifierASTNode {
                name: "x".to_string(),
            },
            expression: Box::new(Expressions::Abstraction(AbstractionASTNode {
                identifier: IdentifierASTNode {
                    name: "y".to_string(),
                },
                expression: Box::new(Expressions::Application(ApplicationASTNode {
                    left: Box::new(AtomicASTNode {
                        atom: Atom::Identifier(IdentifierASTNode {
                            name: "y".to_string(),
                        }),
                    }),
                    right: vec![],
                })),
            })),
        }),
    }
}

pub fn get_file_access_modes_from_string(
    mode: &str,
) -> Result<LambdaFileAccessModes, RuntimeErrors> {
    let mut access_modes: LambdaFileAccessModes = LambdaFileAccessModes {
        write: false,
        read: false,
        append: false,
        create: false,
        truncate: false,
    };

    if mode.is_empty() {
        return Err(RuntimeErrors::UnknownFileAccessMode(
            "empty file access modes".to_string(),
        ));
    }

    for c in mode.chars() {
        if c == 'r' && access_modes.read == false {
            access_modes.read = true;
        } else if c == 'w' && access_modes.write == false {
            access_modes.write = true;
        } else if c == 'a' && access_modes.append == false {
            access_modes.append = true;
        } else if c == 'c' && access_modes.create == false {
            access_modes.create = true;
        } else if c == 't' && access_modes.truncate == false {
            access_modes.truncate = true;
        } else {
            return Err(RuntimeErrors::UnknownFileAccessMode(c.to_string()));
        }
    }
    Ok(access_modes)
}

pub fn get_write_mode_from_string(mode: &str) -> Result<WriteMode, RuntimeErrors> {
    if mode.len() != 1 {
        return Err(RuntimeErrors::UnknownFileWriteMode(
            "write mode is a singular character".to_string(),
        ));
    }

    if mode == "w" {
        return Ok(WriteMode::Write);
    } else if mode == "a" {
        return Ok(WriteMode::Append);
    } else if mode == "t" {
        return Ok(WriteMode::Truncate);
    } else {
        return Err(RuntimeErrors::UnknownFileWriteMode(mode.to_string()));
    }
}

pub fn get_open_mode_from_string(mode: &str) -> Result<OpenMode, RuntimeErrors> {
    if mode == "accept" {
        return Ok(OpenMode::Accept);
    } else if mode == "connect" {
        return Ok(OpenMode::Connect);
    } else if mode == "listen" {
        return Ok(OpenMode::Listen);
    }
    return Err(UnknownOpenMode(mode.to_string()));
}
