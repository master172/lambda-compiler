use std::{
    collections::HashMap,
    fmt::{self},
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Seek, Write},
};

use crate::{
    compiler_definitions::CompilerErrors,
    lexer::{
        self,
        definitions::{LexErrors, Token},
    },
    parser::{
        self,
        definitions::{
            ExpressionASTNode,
            Expressions::{Abstraction, Application},
            ParserErrors, ProgramASTNode,
            Statemets::{Definition, ImportStatement, StatementExpression},
        },
    },
    runtime::{
        definitions::RuntimeErrors::{
            Comp, FailedAbstractionPrint, FileNotOpen, Fmt, InputError, Io, Lex, Parse, Semantics,
            UnknownFileAccessMode, UnknownFileWriteMode, UnknownStream,
        },
        helpers::{
            false_expression, get_file_access_modes_from_string, get_write_mode_from_string,
            true_expression,
        },
    },
    semantic_analyser::{
        canonizer::{Canonicalizer, definitions::CanoniclaizationContext},
        definitions::{SemanticErrors, SemanticStore},
    },
};

pub enum RuntimeErrors {
    FailedAbstractionPrint,
    UnknownStream(i64),
    Io(io::Error),
    Fmt(fmt::Error),
    Lex(LexErrors),
    Parse(ParserErrors),
    Semantics(SemanticErrors),
    InputError(String),
    UnknownFileAccessMode(String),
    UnknownFileWriteMode(String),
    FileNotOpen(String),
    Comp(CompilerErrors),
}

pub struct LambdaFileAccessModes {
    pub write: bool,
    pub read: bool,
    pub append: bool,
    pub create: bool,
    pub truncate: bool,
}

pub enum WriteMode {
    Write,
    Truncate,
    Append,
}

impl fmt::Display for RuntimeErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            FailedAbstractionPrint => write!(f, "failed to print phi abstraction"),
            UnknownStream(stream) => write!(f, "unknown stream: {stream}"),
            Io(err) => write!(f, "Io error {err}"),
            Fmt(err) => write!(f, "Fmt error {err}"),
            Lex(err) => write!(f, "Lexer Error {err}"),
            Parse(err) => write!(f, "Parser Error {err}"),
            Semantics(err) => write!(f, "Semantics Error {err}"),
            InputError(err) => write!(f, "failed converting input to ast with message: {err}"),
            UnknownFileAccessMode(err) => write!(f, "unknown file access mode: {err}"),
            UnknownFileWriteMode(err) => write!(f, "unknown file write mode: {err}"),
            FileNotOpen(err) => write!(f, "{err} not open"),
            Comp(err) => write!(f, "compiler errors: {err}"),
        }
    }
}
pub trait PhiValid {
    fn phi_string(&self) -> Result<String, RuntimeErrors>;
}

pub trait InputReducable {
    fn input_reduce<R: Runtime>(&self, runtime: &mut R)
    -> Result<ExpressionASTNode, RuntimeErrors>;
}

pub trait Runtime {
    fn phi<P: PhiValid>(&mut self, stream_id: i64, value: &P) -> Result<(), RuntimeErrors>;
    fn psi(&mut self, stream_id: i64) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn tau(&mut self, path: &str, access_mode: &str) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn iota(&mut self, path: &str) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn omega<P: PhiValid>(
        &mut self,
        path: &str,
        write_mode: &str,
        value: &P,
    ) -> Result<(), RuntimeErrors>;
    fn rho(&mut self, path: &str) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn xi(
        &mut self,
        resource_id: i64,
        access_mode: &str,
        address: &str,
    ) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn eta(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors>;
    fn delta<P: PhiValid>(&mut self, resource_id: i64, value: &P) -> Result<(), RuntimeErrors>;
    fn epsilon(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors>;
}

pub struct BasicRuntime {
    pub output_buffers: HashMap<i64, Box<dyn Write>>,
    pub input_buffers: HashMap<i64, Box<dyn BufRead>>,
    pub files: HashMap<String, BufReader<File>>,
    semantic_store: SemanticStore,
}

impl BasicRuntime {
    pub fn new(store: SemanticStore) -> BasicRuntime {
        let mut output_buffers: HashMap<i64, Box<dyn Write>> = HashMap::new();
        output_buffers.insert(1, Box::new(io::stdout()));
        output_buffers.insert(2, Box::new(io::stderr()));
        let mut input_buffers: HashMap<i64, Box<dyn BufRead>> = HashMap::new();
        input_buffers.insert(0, Box::new(BufReader::new(io::stdin())));
        BasicRuntime {
            output_buffers,
            input_buffers,
            semantic_store: store,
            files: HashMap::new(),
        }
    }
}

impl Runtime for BasicRuntime {
    fn phi<P: PhiValid>(&mut self, stream_id: i64, value: &P) -> Result<(), RuntimeErrors> {
        let output = value.phi_string()?;
        let stream = self
            .output_buffers
            .get_mut(&stream_id)
            .ok_or(RuntimeErrors::UnknownStream(stream_id))?;

        stream
            .write_all(output.as_bytes())
            .map_err(|err| RuntimeErrors::Io(err))?;

        Ok(())
    }

    fn psi(&mut self, stream_id: i64) -> Result<ExpressionASTNode, RuntimeErrors> {
        let mut input = String::new();

        let bytes_read = self
            .input_buffers
            .get_mut(&stream_id)
            .ok_or(RuntimeErrors::UnknownStream(stream_id))?
            .read_line(&mut input)
            .map_err(|err| Io(err))?;

        if bytes_read == 0 {
            return Err(InputError("unexpected end of input".into()));
        }

        let input = input.trim_end_matches(['\r', '\n']).to_string();

        // first basic parsing
        let tokens: Vec<Token> = lexer::lex_string(input).map_err(|err| Lex(err))?;
        let mut input_ast: ProgramASTNode = parser::parse(tokens).map_err(|err| Parse(err))?;

        // now verification of the ast
        if input_ast.statements.is_empty() {
            return Err(InputError(String::from("input contains no statements")));
        }
        if input_ast.statements.len() > 1 {
            return Err(InputError(String::from(
                "input cannot contain more than one statement",
            )));
        }

        // now semantic specific work (Canonicalization of names)
        let context: CanoniclaizationContext = CanoniclaizationContext::new(&self.semantic_store);
        let mut canonizer = Canonicalizer::new(context);
        canonizer
            .canonicalize(&mut self.semantic_store, &mut input_ast)
            .map_err(|err| Semantics(err))?;

        // now we handle verifying the type of the ast node
        let expression_astnode = match &input_ast.statements[0].statement {
            Definition(_) => {
                return Err(InputError(String::from("defintions not allowed in input")));
            }
            ImportStatement(_) => {
                return Err(InputError(String::from("imports not allowed in input")));
            }
            StatementExpression(expression) => expression,
        };
        match &expression_astnode.expression {
            Abstraction(_) => {}
            Application(_) => {}
            _ => {
                return Err(InputError(String::from(
                    "only regualr lambda expressions are allowed in input",
                )));
            }
        };
        Ok(expression_astnode.clone())
    }

    fn tau(&mut self, path: &str, access_mode: &str) -> Result<ExpressionASTNode, RuntimeErrors> {
        let access = get_file_access_modes_from_string(access_mode)?;
        let file = OpenOptions::new()
            .read(access.read)
            .write(access.write)
            .create(access.create)
            .append(access.append)
            .truncate(access.truncate)
            .open(path);

        let file = match file {
            Ok(val) => val,
            Err(err) => {
                eprintln!("{err}");
                return Ok(false_expression());
            }
        };
        self.files.insert(path.to_string(), BufReader::new(file));
        Ok(true_expression())
    }

    fn omega<P: PhiValid>(
        &mut self,
        path: &str,
        write_mode: &str,
        value: &P,
    ) -> Result<(), RuntimeErrors> {
        let mode = get_write_mode_from_string(write_mode)?;
        let string = value.phi_string()?;

        let file = self
            .files
            .get_mut(path)
            .ok_or(RuntimeErrors::FileNotOpen(path.to_string()))?
            .get_mut();
        match mode {
            WriteMode::Append => {
                file.seek(io::SeekFrom::End(0)).map_err(Io)?;
            }
            WriteMode::Truncate => {
                file.set_len(0).map_err(Io)?;
                file.seek(io::SeekFrom::Start(0)).map_err(Io)?;
            }
            WriteMode::Write => {
                file.seek(io::SeekFrom::Start(0)).map_err(Io)?;
            }
        };
        write!(file, "{};", string).map_err(|err| Io(err))?;

        Ok(())
    }

    fn iota(&mut self, path: &str) -> Result<ExpressionASTNode, RuntimeErrors> {
        if self.files.remove(path).is_some() {
            Ok(true_expression())
        } else {
            Ok(false_expression())
        }
    }

    fn rho(&mut self, path: &str) -> Result<ExpressionASTNode, RuntimeErrors> {
        let reader = self
            .files
            .get_mut(path)
            .ok_or(RuntimeErrors::FileNotOpen(path.to_string()))?;
        let mut contents = String::new();

        let bytes_read = reader.read_line(&mut contents).map_err(Io)?;

        if bytes_read == 0 {
            return Err(InputError("reached end of file".to_string()));
        }

        //tries to get a stream of tokens from the lexer
        let tokens: Vec<Token> = lexer::lex_string(contents).map_err(|err| Lex(err))?;
        let mut input_ast: ProgramASTNode = parser::parse(tokens).map_err(|err| Parse(err))?;

        // now verification of the ast
        if input_ast.statements.is_empty() {
            return Err(InputError(String::from("input contains no statements")));
        }
        if input_ast.statements.len() > 1 {
            return Err(InputError(String::from(
                "input cannot contain more than one statement",
            )));
        }

        // now semantic specific work (Canonicalization of names)
        let context: CanoniclaizationContext = CanoniclaizationContext::new(&self.semantic_store);
        let mut canonizer = Canonicalizer::new(context);
        canonizer
            .canonicalize(&mut self.semantic_store, &mut input_ast)
            .map_err(|err| Semantics(err))?;

        // now we handle verifying the type of the ast node
        let expression_astnode = match &input_ast.statements[0].statement {
            Definition(_) => {
                return Err(InputError(String::from("defintions not allowed in input")));
            }
            ImportStatement(_) => {
                return Err(InputError(String::from("imports not allowed in input")));
            }
            StatementExpression(expression) => expression,
        };
        match &expression_astnode.expression {
            Abstraction(_) => {}
            Application(_) => {}
            _ => {
                return Err(InputError(String::from(
                    "only regualr lambda expressions are allowed in input",
                )));
            }
        };
        Ok(expression_astnode.clone())
    }

    fn xi(
        &mut self,
        resource_id: i64,
        access_mode: &str,
        address: &str,
    ) -> Result<ExpressionASTNode, RuntimeErrors> {
        todo!()
    }

    fn eta(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors> {
        todo!()
    }

    fn delta<P: PhiValid>(&mut self, resource_id: i64, value: &P) -> Result<(), RuntimeErrors> {
        todo!()
    }

    fn epsilon(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors> {
        todo!()
    }
}
