use std::path::{Path, PathBuf};

use serde::Deserialize;
use tokio::fs;

use crate::{color, samac::Archive};

#[derive(Debug, Clone, Default)]
pub struct Args {
    /// The path to the KiCad library to update with downloaded components.
    dir: Option<PathBuf>,

    /// Subdirectory for symbols in the KiCad library. If not specified, symbols will be put directly in the library directory.
    symbol_subdir: Option<String>,

    /// Subdirectory for footprints in the KiCad library. If not specified, footprints will be put directly in the library directory.
    footprint_subdir: Option<String>,

    /// Subdirectory for 3D models in the KiCad library. If not specified, 3D models will be put directly in the library directory.
    model3d_subdir: Option<String>,
}

impl Args {
    pub fn parse<I>(args: &mut I) -> anyhow::Result<Self>
    where
        I: Iterator<Item = String>,
    {
        let mut res = Args::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--" => break, // stop parsing arguments after --
                "--dir" | "-d" => {
                    if let Some(dir) = args.next() {
                        res.dir = Some(PathBuf::from(dir));
                    } else {
                        anyhow::bail!("Expected a value after --dir");
                    }
                }
                "--symbol-subdir" | "-s" => {
                    if let Some(symbol_subdir) = args.next() {
                        res.symbol_subdir = Some(symbol_subdir);
                    } else {
                        anyhow::bail!("Expected a value after --symbol-subdir");
                    }
                }
                "--footprint-subdir" | "-f" => {
                    if let Some(footprint_subdir) = args.next() {
                        res.footprint_subdir = Some(footprint_subdir);
                    } else {
                        anyhow::bail!("Expected a value after --footprint-subdir");
                    }
                }
                "--model3d-subdir" | "-m" => {
                    if let Some(model3d_subdir) = args.next() {
                        res.model3d_subdir = Some(model3d_subdir);
                    } else {
                        anyhow::bail!("Expected a value after --model3d-subdir");
                    }
                }
                _ => {
                    anyhow::bail!("Unknown argument for KiCad library: {}", arg);
                }
            }
        }
        Ok(res)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// The path to the KiCad library to update with downloaded components.
    dir: PathBuf,

    /// Subdirectory for symbols in the KiCad library. If not specified, symbols will be put directly in the library directory.
    symbol_subdir: Option<String>,

    /// Subdirectory for footprints in the KiCad library. If not specified, footprints will be put directly in the library directory.
    footprint_subdir: Option<String>,

    /// Subdirectory for 3D models in the KiCad library. If not specified, 3D models will be put directly in the library directory.
    model3d_subdir: Option<String>,
}

impl TryFrom<Args> for Config {
    type Error = anyhow::Error;

    fn try_from(args: Args) -> Result<Self, Self::Error> {
        let Some(dir) = args.dir else {
            return Err(anyhow::anyhow!(
                "KiCad library directory must be specified either in config file or as a CLI argument"
            ));
        };
        Ok(Config {
            dir,
            symbol_subdir: args.symbol_subdir,
            footprint_subdir: args.footprint_subdir,
            model3d_subdir: args.model3d_subdir,
        })
    }
}

#[cfg(target_os = "windows")]
async fn default_dir() -> PathBuf {
    // on windows, we default to the kicad library in the AppData directory
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kicad_library")
}

#[cfg(not(target_os = "windows"))]
async fn default_dir() -> PathBuf {
    let kicad_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kicad");
    // get the latest version of kicad in the data directory
    // eg. "8.0" or "9.0"
    if let Ok(mut entries) = fs::read_dir(&kicad_dir).await {
        let mut versions = Vec::new();
        while let Some(entry) = entries.next_entry().await.unwrap_or(None) {
            if entry
                .file_type()
                .await
                .unwrap_or_else(|_| panic!("Failed to read file type of {:?}", entry.path()))
                .is_dir()
            {
                if let Some(version) = entry.file_name().to_str() {
                    versions.push(version.to_string());
                }
            }
        }
        versions.sort_unstable_by(|a, b| {
            let a: f32 = a.parse().unwrap_or(0.0);
            let b: f32 = b.parse().unwrap_or(0.0);
            b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(latest_version) = versions.first() {
            return kicad_dir.join(latest_version);
        }
    }

    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kicad_library")
}

#[cfg(target_os = "windows")]
pub async fn default_config() -> Config {
    Config {
        dir: default_dir().await,
        model3d_subdir: None,
        footprint_subdir: None,
        symbol_subdir: None,
    }
}

#[cfg(not(target_os = "windows"))]
pub async fn default_config() -> Config {
    Config {
        dir: default_dir().await,
        model3d_subdir: Some("3dmodels".to_string()),
        footprint_subdir: Some("footprints".to_string()),
        symbol_subdir: Some("symbols".to_string()),
    }
}

impl Config {
    pub fn merge(&mut self, config: Config) {
        self.dir = config.dir;

        if self.symbol_subdir.is_none() {
            self.symbol_subdir = config.symbol_subdir;
        }
        if self.footprint_subdir.is_none() {
            self.footprint_subdir = config.footprint_subdir;
        }
        if self.model3d_subdir.is_none() {
            self.model3d_subdir = config.model3d_subdir;
        }
    }

    pub fn merge_args(&mut self, args: Args) {
        if let Some(dir) = args.dir {
            self.dir = dir;
        }
        if let Some(symbol_subdir) = args.symbol_subdir {
            self.symbol_subdir = Some(symbol_subdir);
        }
        if let Some(footprint_subdir) = args.footprint_subdir {
            self.footprint_subdir = Some(footprint_subdir);
        }
        if let Some(model3d_subdir) = args.model3d_subdir {
            self.model3d_subdir = Some(model3d_subdir);
        }
    }

    pub fn describe(&self, name: &str) {
        let fp = self.footprint_dir(name).display().to_string() + "/";
        let models = self.model3d_dir(name).display().to_string() + "/";
        log::info!(
            "Writing KiCad symbols to: {}",
            color::blue(&self.symbol_file(name).display())
        );
        log::info!("Writing KiCad footprints to: {}", color::blue(&fp));
        log::info!("Writing KiCad 3D models to: {}", color::blue(&models));
    }

    fn symbol_file(&self, name: &str) -> PathBuf {
        let base = if let Some(subdir) = &self.symbol_subdir {
            self.dir.join(subdir)
        } else {
            self.dir.clone()
        };
        base.join(name).with_added_extension("kicad_sym")
    }

    fn footprint_dir(&self, name: &str) -> PathBuf {
        let base = if let Some(subdir) = &self.footprint_subdir {
            self.dir.join(subdir)
        } else {
            self.dir.clone()
        };
        base.join(name).with_added_extension("pretty")
    }

    fn model3d_dir(&self, name: &str) -> PathBuf {
        let base = if let Some(subdir) = &self.model3d_subdir {
            self.dir.join(subdir)
        } else {
            self.dir.clone()
        };
        base.join(name).with_added_extension("3dshapes")
    }
}

pub async fn handle_archive(
    archive: Archive,
    libname: &str,
    config: &Config,
) -> anyhow::Result<()> {
    for entry in archive.entries() {
        let entry_path = Path::new(entry.name());
        let file_name = entry_path.file_name().unwrap();
        match entry.kind() {
            crate::samac::EntryKind::KicadSym => {
                let output_path = config.symbol_file(libname);
                log::info!(
                    "Extracting symbol {}\n -> {}",
                    color::green(&file_name.to_string_lossy()),
                    color::blue(&output_path.display())
                );
                if output_path.exists() {
                    // merge the existing symbol file with the new one
                    let sym_content = archive.extract_to_string(entry).await?;
                    let existing_content = fs::read_to_string(&output_path).await?;
                    let merged_content = merge_symbols(&existing_content, &sym_content)?;
                    fs::write(&output_path, merged_content).await?;
                } else {
                    archive.extract_to_path(entry, output_path).await?;
                }
            }
            crate::samac::EntryKind::KicadMod => {
                let output_dir = config.footprint_dir(libname);
                let output_path = output_dir.join(file_name);
                log::info!(
                    "Extracting footprint {}\n -> {}",
                    color::green(&file_name.to_string_lossy()),
                    color::blue(&output_path.display())
                );
                archive.extract_to_path(entry, output_path).await?;
            }
            crate::samac::EntryKind::Stp3d | crate::samac::EntryKind::Wrl3d => {
                let output_dir = config.model3d_dir(libname);
                let output_path = output_dir.join(file_name);
                log::info!(
                    "Extracting 3D model {}\n -> {}",
                    color::green(&file_name.to_string_lossy()),
                    color::blue(&output_path.display())
                );
                archive.extract_to_path(entry, output_path).await?;
            }
        }
    }
    Ok(())
}

fn merge_symbols(existing: &str, new: &str) -> anyhow::Result<String> {
    // parse the existing symbol file and the new symbol file into a tree structure
    let existing_tree = parse::parse(existing.chars())
        .map_err(|_| anyhow::anyhow!("Failed to parse existing symbol file"))?;
    let new_tree = parse::parse(new.chars())
        .map_err(|_| anyhow::anyhow!("Failed to parse downloaded symbol file"))?;

    // merge the two trees, preferring the new tree in case of conflicts
    let merged_tree = merge_trees(existing_tree, new_tree)?;

    // serialize the merged tree back into a string
    let merged_content = ser::serialize(&merged_tree);
    Ok(merged_content)
}

fn merge_trees(mut existing: ast::Node, new: ast::Node) -> anyhow::Result<ast::Node> {
    if existing.tag != "kicad_symbol_lib" || new.tag != "kicad_symbol_lib" {
        anyhow::bail!("Expected kicad_symbol_library nodes");
    }

    // append the symbols from the new tree into the existing tree
    // we only copy top-level nodes, we don't try to merge individual symbols
    for value in new.values {
        if let ast::Value::Node(node) = value {
            if node.tag == "symbol" {
                existing.values.push(ast::Value::Node(node));
            }
        }
    }

    Ok(existing)
}

// KiCad file parsing and merging logic

mod ast {
    #[derive(Debug, Clone)]
    pub struct Node {
        pub tag: String,
        pub values: Vec<Value>,
    }

    #[derive(Debug, Clone)]
    pub enum Value {
        Ident(String),
        Str(String),
        Int(i64),
        Num(f64),
        Node(Node),
    }
}

mod input {
    use std::iter::FusedIterator;

    /// Position into an input stream
    pub type Pos = usize;

    /// A cursor over an input stream of characters.
    /// It keeps track of the current position in the stream.
    #[derive(Debug, Clone)]
    pub struct Cursor<I> {
        // input iterator
        input: I,
        // current position in the stream
        pos: Pos,
    }

    impl<I> Cursor<I> {
        pub fn new(input: I) -> Self {
            Self {
                input,
                pos: Pos::default(),
            }
        }

        pub fn pos(&self) -> Pos {
            self.pos
        }
    }

    impl<I> Cursor<I>
    where
        I: Iterator<Item = char> + Clone,
    {
        pub fn first(&self) -> Option<char> {
            self.input.clone().next()
        }
    }

    impl<I> Iterator for Cursor<I>
    where
        I: Iterator<Item = char>,
    {
        type Item = char;

        fn next(&mut self) -> Option<Self::Item> {
            let next = self.input.next();
            if let Some(c) = next {
                self.pos += c.len_utf8();
            }
            next
        }
    }

    impl<I> FusedIterator for Cursor<I> where I: FusedIterator<Item = char> {}
}

mod lex {

    use std::iter::FusedIterator;

    use super::input::{Cursor, Pos};

    /// Byte span into an input stream
    /// (first pos, one past last pos)
    pub type Span = (Pos, Pos);

    /// A lexical error
    #[allow(dead_code)]
    #[derive(Debug, Clone)]
    pub enum Error {
        UnexpectedChar {
            pos: Pos,
            expected: char,
            found: char,
        },
        UnexpectedEndOfFile(Pos),
        UnterminatedString {
            span: Span,
        },
        InvalidEscSequence(Span, char),
        InvalidNumber(Span, String),
    }

    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Debug, Clone)]
    pub struct Token {
        pub span: Span,
        pub kind: TokenKind,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum TokenKind {
        OpenPar,
        ClosePar,
        Ident(String),
        StrLit(String),
        IntLit(i64),
        FloatLit(f64),
        Space,
    }

    pub fn tokenize<I>(chars: I) -> Tokenizer<I::IntoIter>
    where
        I: IntoIterator<Item = char>,
    {
        Tokenizer::new(Cursor::new(chars.into_iter()))
    }

    #[derive(Debug, Clone)]
    pub struct Tokenizer<I> {
        cursor: Cursor<I>,
    }

    impl<I> Tokenizer<I> {
        pub fn new(cursor: Cursor<I>) -> Tokenizer<I> {
            Tokenizer { cursor }
        }
    }

    impl<I> Iterator for Tokenizer<I>
    where
        I: Iterator<Item = char> + Clone,
    {
        type Item = Result<Token>;

        fn next(&mut self) -> Option<Result<Token>> {
            let pos = self.cursor.pos();
            let kind = match self.next_token_kind(pos) {
                Ok(Some(kind)) => kind,
                Ok(None) => return None,
                Err(err) => return Some(Err(err)),
            };
            let end = self.cursor.pos();
            Some(Ok(Token {
                kind,
                span: (pos, end),
            }))
        }
    }

    impl<I> FusedIterator for Tokenizer<I> where I: FusedIterator<Item = char> + Clone {}

    impl<I> Tokenizer<I>
    where
        I: Iterator<Item = char> + Clone,
    {
        fn next_char(&mut self) -> Result<(Pos, char)> {
            let pos = self.cursor.pos();
            let Some(c) = self.cursor.next() else {
                return Err(Error::UnexpectedEndOfFile(pos));
            };
            Ok((pos, c))
        }

        fn expect_next(&mut self, c: char) -> Result<()> {
            let (pos, next) = self.next_char()?;
            if next != c {
                Err(Error::UnexpectedChar {
                    pos,
                    expected: c,
                    found: next,
                })
            } else {
                Ok(())
            }
        }
        fn next_token_kind(&mut self, start_pos: Pos) -> Result<Option<TokenKind>> {
            let Some(c) = self.cursor.next() else {
                return Ok(None);
            };
            match c {
                '(' => Ok(Some(TokenKind::OpenPar)),
                ')' => Ok(Some(TokenKind::ClosePar)),
                '"' => {
                    let buf = self.parse_string(start_pos)?;
                    Ok(Some(TokenKind::StrLit(buf)))
                }
                '-' | '+' | '0'..='9' => {
                    let kind = self.parse_number(start_pos, c)?;
                    Ok(Some(kind))
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let buf = self.parse_ident(c)?;
                    Ok(Some(TokenKind::Ident(buf)))
                }
                c if c.is_ascii_whitespace() => {
                    loop {
                        let c = self.cursor.first();
                        match c {
                            Some(c) if c.is_ascii_whitespace() => {
                                self.cursor.next();
                            }
                            _ => break,
                        }
                    }
                    Ok(Some(TokenKind::Space))
                }
                _ => Ok(None),
            }
        }

        fn parse_esc_sequence(&mut self, start_pos: Pos) -> Result<char> {
            let Some(c) = self.cursor.next() else {
                return Err(Error::UnexpectedEndOfFile(start_pos));
            };
            match c {
                '\\' => Ok('\\'),
                'n' => Ok('\n'),
                'r' => Ok('\r'),
                't' => Ok('\t'),
                _ => Err(Error::InvalidEscSequence((start_pos, self.cursor.pos()), c)),
            }
        }
        fn parse_string(&mut self, start_pos: Pos) -> Result<String> {
            let mut buf = String::new();
            loop {
                let pos = self.cursor.pos();
                match self.cursor.next() {
                    None => return Err(Error::UnexpectedEndOfFile(pos)),
                    Some('"') => break,
                    Some('\n') => {
                        return Err(Error::UnterminatedString {
                            span: (start_pos, self.cursor.pos()),
                        });
                    }
                    Some('\r') => {
                        self.expect_next('\n')?;
                        return Err(Error::UnterminatedString {
                            span: (start_pos, self.cursor.pos()),
                        });
                    }
                    Some('\\') => {
                        buf.push(self.parse_esc_sequence(pos)?);
                    }
                    Some(c) => buf.push(c),
                }
            }
            Ok(buf)
        }

        fn parse_number(&mut self, start_pos: Pos, first: char) -> Result<TokenKind> {
            let mut s = String::from(first);
            let mut was_e = false;
            loop {
                let c = self.cursor.first();
                match c {
                    Some(c @ ('0'..='9' | '.')) => {
                        self.cursor.next();
                        s.push(c);
                        was_e = false;
                    }
                    Some(c @ ('e' | 'E')) => {
                        self.cursor.next();
                        s.push(c);
                        was_e = true;
                    }
                    Some(c @ ('+' | '-')) if was_e => {
                        self.cursor.next();
                        s.push(c);
                        was_e = false;
                    }
                    _ => break,
                }
            }

            match s.parse::<i64>() {
                Ok(n) => return Ok(TokenKind::IntLit(n)),
                _ => {}
            }

            match s.parse::<f64>() {
                Ok(n) => return Ok(TokenKind::FloatLit(n)),
                _ => {}
            }

            Err(Error::InvalidNumber((start_pos, self.cursor.pos()), s))
        }

        fn parse_ident(&mut self, first: char) -> Result<String> {
            let mut buf = String::from(first);
            loop {
                let c = self.cursor.first();
                match c {
                    Some(c @ ('a'..='z' | 'A'..='Z' | '0'..='9' | '_')) => {
                        self.cursor.next();
                        buf.push(c);
                    }
                    _ => break,
                }
            }
            Ok(buf)
        }
    }
}

mod parse {
    use super::ast;
    use super::lex::{self, Span, Token, TokenKind};

    #[allow(dead_code)]
    #[derive(Debug, Clone)]
    pub enum Error {
        Lex(lex::Error),
        UnexpectedEndOfInput(Span),
        UnexpectedToken(Token, Option<String>),
    }

    impl From<lex::Error> for Error {
        fn from(err: lex::Error) -> Self {
            Error::Lex(err)
        }
    }

    pub type Result<T> = std::result::Result<T, Error>;

    pub fn parse<I>(input: I) -> Result<ast::Node>
    where
        I: Iterator<Item = char> + Clone,
    {
        let tokens = lex::tokenize(input);
        let mut parser = Parser::new(tokens);
        parser.parse_node()
    }

    pub struct Parser<T> {
        tokens: T,
        last_span: Span,
    }

    impl<T> Parser<T> {
        pub fn new(tokens: T) -> Self {
            Self {
                tokens,
                last_span: Span::default(),
            }
        }
    }

    impl<T> Parser<T>
    where
        T: Iterator<Item = lex::Result<Token>> + Clone,
    {
        fn parse_node(&mut self) -> Result<ast::Node> {
            self.ignore_space();
            self.expect_token(TokenKind::OpenPar)?;
            let tag = match self.expect_next_token()? {
                Token {
                    kind: TokenKind::Ident(tag),
                    ..
                } => tag,
                token => {
                    return Err(Error::UnexpectedToken(
                        token,
                        Some("Expected identifier as node tag".to_string()),
                    ));
                }
            };
            let mut values = Vec::new();
            loop {
                match self.first_token() {
                    Ok(Some(Token {
                        kind: TokenKind::ClosePar,
                        ..
                    })) => {
                        self.bump_token();
                        break;
                    }
                    Ok(Some(Token {
                        kind: TokenKind::Space,
                        ..
                    })) => {
                        self.bump_token();
                    }
                    Ok(Some(Token {
                        kind: TokenKind::OpenPar,
                        ..
                    })) => {
                        let node = self.parse_node()?;
                        values.push(ast::Value::Node(node));
                    }
                    Ok(Some(Token {
                        kind: TokenKind::Ident(ident),
                        ..
                    })) => {
                        self.bump_token();
                        values.push(ast::Value::Ident(ident));
                    }
                    Ok(Some(Token {
                        kind: TokenKind::StrLit(s),
                        ..
                    })) => {
                        self.bump_token();
                        values.push(ast::Value::Str(s));
                    }
                    Ok(Some(Token {
                        kind: TokenKind::IntLit(n),
                        ..
                    })) => {
                        self.bump_token();
                        values.push(ast::Value::Int(n));
                    }
                    Ok(Some(Token {
                        kind: TokenKind::FloatLit(n),
                        ..
                    })) => {
                        self.bump_token();
                        values.push(ast::Value::Num(n));
                    }
                    Ok(None) => return Err(Error::UnexpectedEndOfInput(self.last_span)),
                    Err(err) => return Err(Error::Lex(err)),
                }
            }

            Ok(ast::Node { tag, values })
        }

        fn next_token(&mut self) -> lex::Result<Option<Token>> {
            let tok = self.tokens.next().transpose()?;
            if let Some(tok) = &tok {
                self.last_span = tok.span;
            }
            Ok(tok)
        }

        fn expect_next_token(&mut self) -> Result<Token> {
            let Some(tok) = self.next_token()? else {
                return Err(Error::UnexpectedEndOfInput(self.last_span));
            };
            Ok(tok)
        }

        fn expect_token(&mut self, tok_kind: TokenKind) -> Result<Span> {
            let tok = self.expect_next_token()?;
            if tok.kind != tok_kind {
                Err(Error::UnexpectedToken(tok, None))
            } else {
                Ok(tok.span)
            }
        }
        fn first_token(&self) -> lex::Result<Option<Token>> {
            self.tokens.clone().next().transpose()
        }

        fn bump_token(&mut self) {
            self.next_token().unwrap();
        }

        fn ignore_space(&mut self) {
            loop {
                match self.first_token() {
                    Ok(Some(Token {
                        kind: TokenKind::Space,
                        ..
                    })) => self.bump_token(),
                    _ => break,
                }
            }
        }
    }
}

mod ser {

    use super::ast;

    pub fn serialize(node: &ast::Node) -> String {
        let mut serializer = Serializer::new();
        serializer.serialize_node(node.clone());
        serializer.output
    }

    struct Serializer {
        output: String,
        indent: usize,
    }

    impl Serializer {
        fn new() -> Self {
            Self {
                output: String::new(),
                indent: 0,
            }
        }

        fn serialize_node(&mut self, node: ast::Node) {
            self.output.push('(');
            self.output.push_str(&node.tag);
            let mut seen_nl = false;
            for value in node.values {
                self.output.push(' ');
                if self.serialize_value(value) {
                    seen_nl = true;
                }
            }
            if seen_nl {
                self.output.push('\n');
                for _ in 0..self.indent {
                    self.output.push(' ');
                }
            }
            self.output.push(')');
        }

        fn serialize_value(&mut self, value: ast::Value) -> bool {
            let mut seen_nl = false;
            match value {
                ast::Value::Ident(s) => self.output.push_str(&s),
                ast::Value::Str(s) => {
                    self.output.push('"');
                    for c in s.chars() {
                        match c {
                            '\\' => self.output.push_str("\\\\"),
                            '"' => self.output.push_str("\\\""),
                            '\n' => self.output.push_str("\\n"),
                            '\r' => self.output.push_str("\\r"),
                            '\t' => self.output.push_str("\\t"),
                            c => self.output.push(c),
                        }
                    }
                    self.output.push('"');
                }
                ast::Value::Int(n) => self.output.push_str(&n.to_string()),
                ast::Value::Num(n) => self.output.push_str(&n.to_string()),
                ast::Value::Node(node) => {
                    self.output.push('\n');
                    self.indent += 2;
                    for _ in 0..self.indent {
                        self.output.push(' ');
                    }
                    self.serialize_node(node);
                    self.indent -= 2;
                    seen_nl = true;
                }
            }
            seen_nl
        }
    }
}
