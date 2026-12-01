use std::{
    collections::{HashMap, HashSet},
    fmt::{self},
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Seek, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    string::FromUtf8Error,
};

use crate::{
    compiler_definitions::CompilerErrors,
    lexer::{
        self,
        definitions::{
            LexErrors,
            Token::{self},
        },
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
            Comp, FailedAbstractionPrint, FileAlreadyOpen, FileNotOpen, Fmt, InputError,
            InvalidResourceId, Io, Lex, Parse, ResourceInUse, ResourceNotFound, Semantics,
            StringParseFailed, UnknownFileAccessMode, UnknownFileWriteMode, UnknownOpenMode,
            UnknownStream,
        },
        helpers::{
            false_expression, get_file_access_modes_from_string, get_open_mode_from_string,
            get_write_mode_from_string, true_expression,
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
    FileAlreadyOpen(String),
    Comp(CompilerErrors),
    ResourceInUse(i64),
    UnknownOpenMode(String),
    ResourceNotFound(i64),
    InvalidResourceId(String),
    StringParseFailed(FromUtf8Error),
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

#[derive(PartialEq, Eq)]
pub enum OpenMode {
    Listen,
    Connect,
    Accept,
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
            ResourceInUse(err) => write!(f, "network resource in use {err}"),
            UnknownOpenMode(err) => write!(f, "unknown open mode {err}"),
            ResourceNotFound(err) => write!(f, "network resource not found {err}"),
            InvalidResourceId(err) => write!(f, "invalid resource id for tcp accept {err}"),
            StringParseFailed(err) => write!(f, "failed to parse incoming bytes in network: {err}"),
            FileAlreadyOpen(err) => write!(f, "file already open {err}"),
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
    output_buffers: HashMap<i64, Box<dyn Write>>,
    input_buffers: HashMap<i64, Box<dyn BufRead>>,
    files: HashMap<String, BufReader<File>>,
    files_in_use: HashSet<PathBuf>,
    resources_in_use: HashSet<i64>,
    listners: HashMap<i64, TcpListener>,
    streams: HashMap<i64, TcpStream>,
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
            resources_in_use: HashSet::new(),
            listners: HashMap::new(),
            streams: HashMap::new(),
            semantic_store: store,
            files: HashMap::new(),
            files_in_use: HashSet::new(),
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
        let input = format!("{input};");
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
        let path_buf = fs::canonicalize(path).map_err(Io)?;
        if self.files_in_use.contains(&path_buf) {
            return Err(FileAlreadyOpen(path_buf.display().to_string()));
        }
        self.files_in_use.insert(path_buf);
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
        let path_buf = fs::canonicalize(path).map_err(Io)?;
        if !self.files_in_use.contains(&path_buf) {
            return Err(FileNotOpen(path_buf.display().to_string()));
        }
        if self.files.remove(path).is_some() {
            self.files_in_use.remove(&path_buf);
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
        let open_mode = get_open_mode_from_string(access_mode)?;
        if self.resources_in_use.contains(&resource_id) && open_mode != OpenMode::Accept {
            return Err(ResourceInUse(resource_id));
        }

        match open_mode {
            OpenMode::Accept => {
                let listner_id: i64 = address
                    .parse()
                    .map_err(|_| InvalidResourceId(address.to_string()))?;

                if self.resources_in_use.contains(&resource_id) {
                    return Err(ResourceInUse(resource_id));
                }

                let listner = self
                    .listners
                    .get_mut(&listner_id)
                    .ok_or(ResourceNotFound(listner_id))?;

                let (stream, _) = listner.accept().map_err(Io)?;
                self.streams.insert(resource_id, stream);
                self.resources_in_use.insert(resource_id);
            }
            OpenMode::Connect => {
                let stream = match TcpStream::connect(address) {
                    Ok(val) => val,
                    Err(err) => {
                        eprintln!("{err}");
                        return Ok(false_expression());
                    }
                };
                self.streams.insert(resource_id, stream);
                self.resources_in_use.insert(resource_id);
            }
            OpenMode::Listen => {
                let listner = match TcpListener::bind(address) {
                    Ok(val) => val,
                    Err(err) => {
                        eprintln!("{err}");
                        return Ok(false_expression());
                    }
                };
                self.listners.insert(resource_id, listner);
                self.resources_in_use.insert(resource_id);
            }
        }

        Ok(true_expression())
    }

    fn eta(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors> {
        if let Some(_) = self.streams.remove(&resource_id) {
            self.resources_in_use.remove(&resource_id);
            return Ok(true_expression());
        }
        if let Some(_) = self.listners.remove(&resource_id) {
            self.resources_in_use.remove(&resource_id);
            return Ok(true_expression());
        }

        eprintln!("failed to find network resource to close {resource_id}");
        return Ok(false_expression());
    }

    fn delta<P: PhiValid>(&mut self, resource_id: i64, value: &P) -> Result<(), RuntimeErrors> {
        if !self.resources_in_use.contains(&resource_id) {
            return Err(ResourceNotFound(resource_id));
        }
        let payload = format!("{};", value.phi_string()?);
        let payload = payload.as_bytes();
        let len =
            u32::try_from(payload.len()).map_err(|_| InputError("message to long".to_string()))?;
        let len = len.to_be_bytes();

        let mut stream = self
            .streams
            .get(&resource_id)
            .ok_or(ResourceNotFound(resource_id))?;
        stream.write_all(&len).map_err(|err| Io(err))?;
        stream.write_all(&payload).map_err(|err| Io(err))?;
        stream.flush().map_err(|err| Io(err))?;

        Ok(())
    }

    fn epsilon(&mut self, resource_id: i64) -> Result<ExpressionASTNode, RuntimeErrors> {
        if !self.resources_in_use.contains(&resource_id) {
            return Err(ResourceNotFound(resource_id));
        }
        let mut len_bytes = [0u8; 4];
        let mut stream = self
            .streams
            .get(&resource_id)
            .ok_or(ResourceNotFound(resource_id))?;
        stream.read_exact(&mut len_bytes).map_err(|err| Io(err))?;
        let len = u32::from_be_bytes(len_bytes) as usize;

        const MAX_MESSAGE_SIZE: usize = 1024 * 1024;
        if len > MAX_MESSAGE_SIZE {
            return Err(InputError("message too large".to_string()));
        }

        let mut buffer = vec![0u8; len];
        stream.read_exact(&mut buffer).map_err(|err| Io(err))?;

        let input = String::from_utf8(buffer).map_err(|err| StringParseFailed(err))?;
        if input.len() == 0 {
            return Err(InputError("reached end of file".to_string()));
        }

        //tries to get a stream of tokens from the lexer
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
}
