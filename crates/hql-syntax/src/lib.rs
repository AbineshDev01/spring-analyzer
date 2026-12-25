//! Hibernate HQL syntax recognition for editor diagnostics.

// The ANTLR output is kept byte-for-byte reproducible.
#[rustfmt::skip]
#[allow(clippy::all)]
mod hqllexer;
#[rustfmt::skip]
#[allow(clippy::all)]
mod hqlparser;
#[rustfmt::skip]
#[allow(clippy::all)]
mod hqlparserlistener;

use std::{cell::RefCell, error::Error, ops::Range, rc::Rc};

use antlr4rust::{
    common_token_stream::CommonTokenStream,
    error_listener::ErrorListener,
    error_strategy::BailErrorStrategy,
    errors::ANTLRError,
    input_stream::InputStream,
    int_stream::IntStream,
    parser::Parser,
    recognizer::Recognizer,
    token::{Token, TOKEN_EOF},
    token_factory::TokenFactory,
};

const MAX_BYTES: usize = 32 * 1024;
const MAX_TOKENS: usize = 1024;
const MAX_NESTING: usize = 8;

/// A reason to skip syntax validation for an over-budget query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Input,
    Tokens,
    Nesting,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    Syntax(SyntaxError),
    Limit(Limit),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    /// Half-open UTF-8 byte range in the supplied query. Empty at EOF.
    pub span: Range<usize>,
    pub message: String,
}

/// Checks Hibernate 7.4.15 HQL syntax without constructing a parse tree.
/// The caller can skip diagnostics on [`ValidationError::Limit`].
pub fn validate(query: &str) -> Result<(), ValidationError> {
    if query.len() > MAX_BYTES {
        return Err(ValidationError::Limit(Limit::Input));
    }

    let errors = Errors::default();
    let mut lexer = hqllexer::HqlLexer::new(InputStream::new(query));
    lexer.remove_error_listeners();
    lexer.add_error_listener(Box::new(errors.clone()));
    let mut tokens = CommonTokenStream::new(lexer);
    check_limits(&mut tokens).map_err(ValidationError::Limit)?;
    if let Some(error) = errors.take(query) {
        return Err(ValidationError::Syntax(error));
    }

    // The stream buffers the tokens for the preflight above and can replay them.
    tokens.reset();
    // Default recovery can retain rule contexts whose weak parents have been dropped.
    let mut parser =
        hqlparser::HqlParser::with_strategy(tokens, Box::new(BailErrorStrategy::new()));
    parser.build_parse_trees = false;
    parser.remove_error_listeners();
    parser.add_error_listener(Box::new(errors.clone()));
    let result = parser.statement();
    if let Some(error) = errors.take(query) {
        return Err(ValidationError::Syntax(error));
    }
    result.map(|_| ()).map_err(|error| {
        let token = error
            .source()
            .and_then(|source| source.source())
            .and_then(|cause| cause.downcast_ref::<ANTLRError>())
            .and_then(ANTLRError::get_offending_token);
        let (start, stop) = match token {
            Some(token) => (token.get_start(), token.get_stop()),
            None => {
                let token = parser.get_current_token();
                (token.get_start(), token.get_stop())
            }
        };
        ValidationError::Syntax(SyntaxError {
            span: span(query, start, Some(stop + 1)),
            message: if start == query.len() as isize {
                "Unexpected end of HQL query".to_owned()
            } else {
                "Unexpected token in HQL query".to_owned()
            },
        })
    })
}

fn check_limits(tokens: &mut impl IntStream) -> Result<(), Limit> {
    use hqllexer::{CASE, LEFT_BRACKET, LEFT_PAREN, MINUS, NOT, PLUS, RIGHT_BRACKET, RIGHT_PAREN};

    let mut groups = Vec::new();
    let (mut group_depth, mut prefixes, mut case_depth, mut index_accesses) = (0, 0, 0, 0);
    for _ in 0..MAX_TOKENS {
        let kind = tokens.la(1);
        if kind == TOKEN_EOF {
            return Ok(());
        }
        match kind {
            NOT | PLUS | MINUS => prefixes += 1,
            LEFT_PAREN | LEFT_BRACKET => {
                let cost = 1 + std::mem::take(&mut prefixes);
                groups.push((kind, cost));
                group_depth += cost;
                // Indexed paths can recurse across successive brackets.
                index_accesses += usize::from(kind == LEFT_BRACKET);
            }
            RIGHT_PAREN | RIGHT_BRACKET => {
                let opening = if kind == RIGHT_PAREN {
                    LEFT_PAREN
                } else {
                    LEFT_BRACKET
                };
                if let Some(&(_, cost)) = groups.last().filter(|&&(kind, _)| kind == opening) {
                    groups.pop();
                    group_depth -= cost;
                }
                prefixes = 0;
            }
            CASE => {
                // END can be an identifier, so it cannot reliably close a CASE here.
                case_depth += 1 + std::mem::take(&mut prefixes);
            }
            _ => prefixes = 0,
        }
        if group_depth + case_depth + prefixes > MAX_NESTING || index_accesses > MAX_NESTING {
            return Err(Limit::Nesting);
        }
        tokens.consume();
    }
    if tokens.la(1) == TOKEN_EOF {
        Ok(())
    } else {
        Err(Limit::Tokens)
    }
}

#[derive(Clone, Default)]
struct Errors(Rc<RefCell<Option<ReportedError>>>);

struct ReportedError {
    start: isize,
    end: Option<isize>,
    message: String,
}

impl Errors {
    fn take(&self, query: &str) -> Option<SyntaxError> {
        self.0.borrow_mut().take().map(|error| SyntaxError {
            span: span(query, error.start, error.end),
            message: error.message,
        })
    }
}

impl<'input, T: Recognizer<'input>> ErrorListener<'input, T> for Errors {
    fn syntax_error(
        &self,
        _: &T,
        token: Option<&<T::TF as TokenFactory<'input>>::Inner>,
        _: isize,
        _: isize,
        message: &str,
        error: Option<&ANTLRError>,
    ) {
        self.0.borrow_mut().get_or_insert_with(|| {
            let (start, end) = match (token, error) {
                (Some(token), _) => (token.get_start(), Some(token.get_stop() + 1)),
                (_, Some(ANTLRError::LexerNoAltError { start_index })) => (*start_index, None),
                _ => (isize::MAX, None),
            };
            ReportedError {
                start,
                end,
                message: message.to_owned(),
            }
        });
    }
}

fn span(query: &str, start: isize, end: Option<isize>) -> Range<usize> {
    let mut start = start.clamp(0, query.len() as isize) as usize;
    while !query.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = match end {
        Some(end) => end.clamp(start as isize, query.len() as isize) as usize,
        None => start + query[start..].chars().next().map_or(0, char::len_utf8),
    };
    while !query.is_char_boundary(end) {
        end += 1;
    }
    start..end
}
