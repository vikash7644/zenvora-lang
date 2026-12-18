//! Portable QORVYNT source lexer shared by native and WebAssembly builds.
//! This crate intentionally has no host, filesystem, network, or crypto dependencies.

const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;
const MAX_SOURCE_TOKENS: usize = 1_000_000;
const MAX_BYTECODE_STRING_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Number(i64), String(String), Bool(bool), Ident(String), And, Or, Not, Plus, Minus, Star, Slash,
    LParen, RParen, LBracket, RBracket, Comma, EqEq, NotEq, Less, LessEq, Greater, GreaterEq, End,
}

pub fn lex_with_columns(input: &str) -> Result<(Vec<Token>, Vec<usize>), String> {
    if input.len() > MAX_SOURCE_BYTES {
        return Err(format!("source exceeds safety limit ({MAX_SOURCE_BYTES} bytes)"));
    }
    let mut out = Vec::new();
    let mut columns = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let token_column = i + 1;
        if c.is_whitespace() { i += 1; continue; }
        if c == '#' { break; }
        if out.len() >= MAX_SOURCE_TOKENS {
            return Err(format!("column {}: token count exceeds safety limit ({MAX_SOURCE_TOKENS})", token_column));
        }
        if c == '"' {
            i += 1;
            let mut value = String::new();
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                match ch {
                    '"' => { closed = true; break; }
                    '\\' => {
                        if i >= chars.len() { return Err(format!("column {}: unterminated escape in string literal", i + 1)); }
                        let escaped = chars[i];
                        i += 1;
                        match escaped {
                            '"' => value.push('"'),
                            '\\' => value.push('\\'),
                            'n' => value.push('\n'),
                            'r' => value.push('\r'),
                            't' => value.push('\t'),
                            _ => return Err(format!("column {}: unsupported string escape '\\{escaped}'", i)),
                        }
                    }
                    _ => value.push(ch),
                }
            }
            if !closed { return Err(format!("column {}: unterminated string literal", chars.len() + 1)); }
            if value.len() > MAX_BYTECODE_STRING_BYTES {
                return Err(format!("string literal exceeds safety limit ({} bytes)", MAX_BYTECODE_STRING_BYTES));
            }
            out.push(Token::String(value));
            columns.push(token_column);
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
            let n: String = chars[start..i].iter().collect();
            out.push(Token::Number(n.parse().map_err(|_| format!("column {}: invalid integer: {n}", start + 1))?));
            columns.push(start + 1);
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
            let ident: String = chars[start..i].iter().collect();
            match ident.as_str() {
                "true" => out.push(Token::Bool(true)),
                "false" => out.push(Token::Bool(false)),
                "and" => out.push(Token::And),
                "or" => out.push(Token::Or),
                "not" => out.push(Token::Not),
                _ => out.push(Token::Ident(ident)),
            }
            columns.push(start + 1);
            continue;
        }
        // Handle two-character operators (==, !=, <=, >=) by peeking the next char
        // and advancing `i` one extra position inside the branch so the final
        // `i += 1` after the match moves past both characters.
        let token = match c {
            '+' => Token::Plus, '-' => Token::Minus, '*' => Token::Star, '/' => Token::Slash,
            '(' => Token::LParen, ')' => Token::RParen, '[' => Token::LBracket, ']' => Token::RBracket, ',' => Token::Comma,
            '=' if i + 1 < chars.len() && chars[i + 1] == '=' => { i += 1; Token::EqEq }
            '!' if i + 1 < chars.len() && chars[i + 1] == '=' => { i += 1; Token::NotEq }
            '<' if i + 1 < chars.len() && chars[i + 1] == '=' => { i += 1; Token::LessEq }
            '>' if i + 1 < chars.len() && chars[i + 1] == '=' => { i += 1; Token::GreaterEq }
            '<' => Token::Less,
            '>' => Token::Greater,
            _ => return Err(format!("column {}: unexpected character '{c}'", i + 1)),
        };
        out.push(token);
        columns.push(token_column);
        i += 1;
    }
    if out.len() >= MAX_SOURCE_TOKENS {
        return Err(format!("column {}: token count exceeds safety limit ({MAX_SOURCE_TOKENS})", chars.len() + 1));
    }
    out.push(Token::End);
    columns.push(chars.len() + 1);
    Ok((out, columns))
}


/// Portable expression tree with no VM or host-specific bytecode instructions.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(i64), String(String), Bool(bool), Variable(String),
    Unary { op: UnaryOp, value: Box<Expr> },
    Binary { op: BinaryOp, left: Box<Expr>, right: Box<Expr> },
    Call { name: String, args: Vec<Expr> },
    Index { value: Box<Expr>, index: Box<Expr> },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp { Negate, Not }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp { Or, And, Eq, NotEq, Less, LessEq, Greater, GreaterEq, Add, Subtract, Multiply, Divide }

// Keep the recursive-descent parser below conservative test-thread stack limits.
const MAX_EXPRESSION_NESTING: usize = 64;
const MAX_EXPRESSION_NODES: usize = 4096;

/// Parse one complete token stream, including its terminal End token.
pub fn parse_expression(tokens: &[Token]) -> Result<Expr, String> {
    let mut parser = ExpressionParser { tokens, pos: 0, depth: 0, nodes: 0 };
    let expression = parser.logical_or()?;
    if parser.peek() != &Token::End { return Err(format!("unexpected token {:?}", parser.peek())); }
    Ok(expression)
}
struct ExpressionParser<'a> { tokens: &'a [Token], pos: usize, depth: usize, nodes: usize }
impl<'a> ExpressionParser<'a> {
    fn peek(&self) -> &Token { self.tokens.get(self.pos).unwrap_or(&Token::End) }
    fn account_node(&mut self) -> Result<(), String> {
        self.nodes += 1;
        if self.nodes > MAX_EXPRESSION_NODES {
            return Err(format!("expression node count exceeds safety limit ({MAX_EXPRESSION_NODES})"));
        }
        Ok(())
    }
    fn take(&mut self) -> Token {
        let token = self.peek().clone();
        if self.pos < self.tokens.len() { self.pos += 1; }
        token
    }
    fn logical_or(&mut self) -> Result<Expr, String> {
        let mut left = self.logical_and()?;
        while self.peek() == &Token::Or {
            self.take(); let right = self.logical_and()?;
            self.account_node()?;
            left = Expr::Binary { op: BinaryOp::Or, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn logical_and(&mut self) -> Result<Expr, String> {
        let mut left = self.comparison()?;
        while self.peek() == &Token::And {
            self.take(); let right = self.comparison()?;
            self.account_node()?;
            left = Expr::Binary { op: BinaryOp::And, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn comparison(&mut self) -> Result<Expr, String> {
        let left = self.additive()?;
        let op = match self.peek() {
            Token::EqEq => BinaryOp::Eq, Token::NotEq => BinaryOp::NotEq,
            Token::Less => BinaryOp::Less, Token::LessEq => BinaryOp::LessEq,
            Token::Greater => BinaryOp::Greater, Token::GreaterEq => BinaryOp::GreaterEq,
            _ => return Ok(left),
        };
        self.take(); let right = self.additive()?;
        self.account_node()?;
        Ok(Expr::Binary { op, left: Box::new(left), right: Box::new(right) })
    }
    fn additive(&mut self) -> Result<Expr, String> {
        let mut left = self.term()?;
        loop {
            let op = match self.peek() { Token::Plus => BinaryOp::Add, Token::Minus => BinaryOp::Subtract, _ => break };
            self.take(); let right = self.term()?;
            self.account_node()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn term(&mut self) -> Result<Expr, String> {
        let mut left = self.factor()?;
        loop {
            let op = match self.peek() { Token::Star => BinaryOp::Multiply, Token::Slash => BinaryOp::Divide, _ => break };
            self.take(); let right = self.factor()?;
            self.account_node()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }
    fn factor(&mut self) -> Result<Expr, String> {
        if self.depth >= MAX_EXPRESSION_NESTING {
            return Err(format!("expression nesting exceeds safety limit ({MAX_EXPRESSION_NESTING})"));
        }
        self.depth += 1; let result = self.factor_inner(); self.depth -= 1; result
    }
    fn factor_inner(&mut self) -> Result<Expr, String> {
        let expression = match self.take() {
            Token::Number(v) => { self.account_node()?; Expr::Number(v) },
            Token::String(v) => { self.account_node()?; Expr::String(v) },
            Token::Bool(v) => { self.account_node()?; Expr::Bool(v) },
            Token::Ident(name) if self.peek() == &Token::LParen => {
                self.take(); let mut args = Vec::new();
                if self.peek() != &Token::RParen {
                    loop {
                        args.push(self.logical_or()?);
                        match self.take() {
                            Token::Comma => continue, Token::RParen => break,
                            other => return Err(format!("expected ',' or ')' in function call, found {other:?}")),
                        }
                    }
                } else { self.take(); }
                self.account_node()?;
                Expr::Call { name, args }
            }
            Token::Ident(name) => { self.account_node()?; Expr::Variable(name) },
            Token::Minus => { let value = self.factor()?; self.account_node()?; Expr::Unary { op: UnaryOp::Negate, value: Box::new(value) } },
            Token::Not => { let value = self.factor()?; self.account_node()?; Expr::Unary { op: UnaryOp::Not, value: Box::new(value) } },
            Token::LParen => {
                let inner = self.logical_or()?;
                if self.take() != Token::RParen { return Err("expected ')'".into()); }
                inner
            }
            other => return Err(format!("expected a number, variable, or '(', found {other:?}")),
        };
        let mut value = expression;
        while self.peek() == &Token::LBracket {
            self.take(); let index = self.logical_or()?;
            if self.take() != Token::RBracket { return Err("expected ']' after index expression".into()); }
            self.account_node()?;
            value = Expr::Index { value: Box::new(value), index: Box::new(index) };
        }
        Ok(value)
    }
}


#[cfg(test)]
mod tests {
    use super::{lex_with_columns, Token};

    #[test]
    fn lexes_strings_without_interpreting_language_punctuation() {
        let (tokens, _) = lex_with_columns(r#""x := [1, 2] # text" show 7"#).unwrap();
        assert_eq!(tokens[0], Token::String("x := [1, 2] # text".into()));
        assert_eq!(tokens[1], Token::Ident("show".into()));
        assert_eq!(tokens[2], Token::Number(7));
    }

    #[test]
    fn comments_terminate_the_current_lexer_input() {
        let (tokens, _) = lex_with_columns("show 1 # comment").unwrap();
        assert_eq!(tokens, vec![
            Token::Ident("show".into()),
            Token::Number(1),
            Token::End,
        ]);
    }

    #[test]
    fn reports_unterminated_string_and_invalid_escape() {
        assert!(lex_with_columns(r#""unfinished"#).unwrap_err().contains("unterminated string"));
        assert!(lex_with_columns(r#""bad\q""#).unwrap_err().contains("unsupported string escape"));
    }


    #[test]
    fn parses_operator_precedence_into_portable_ast() {
        let (tokens, _) = lex_with_columns("1 + 2 * 3 == 7 and true").unwrap();
        let ast = super::parse_expression(&tokens).unwrap();
        assert_eq!(ast, super::Expr::Binary {
            op: super::BinaryOp::And,
            left: Box::new(super::Expr::Binary {
                op: super::BinaryOp::Eq,
                left: Box::new(super::Expr::Binary {
                    op: super::BinaryOp::Add,
                    left: Box::new(super::Expr::Number(1)),
                    right: Box::new(super::Expr::Binary {
                        op: super::BinaryOp::Multiply,
                        left: Box::new(super::Expr::Number(2)),
                        right: Box::new(super::Expr::Number(3)),
                    }),
                }),
                right: Box::new(super::Expr::Number(7)),
            }),
            right: Box::new(super::Expr::Bool(true)),
        });
    }

    #[test]
    fn parses_calls_nested_arguments_and_index_expressions() {
        let (tokens, _) = lex_with_columns("sum(items[1 + 2], -value, not false)").unwrap();
        let ast = super::parse_expression(&tokens).unwrap();
        assert!(matches!(ast, super::Expr::Call { name, args }
            if name == "sum" && args.len() == 3
                && matches!(&args[0], super::Expr::Index { .. })
                && matches!(&args[1], super::Expr::Unary { op: super::UnaryOp::Negate, .. })
                && matches!(&args[2], super::Expr::Unary { op: super::UnaryOp::Not, .. })));
    }

    #[test]
    fn rejects_trailing_tokens_and_unclosed_groups() {
        let (trailing, _) = lex_with_columns("1 2").unwrap();
        assert!(super::parse_expression(&trailing).unwrap_err().contains("unexpected token"));
        let (unclosed, _) = lex_with_columns("(1 + 2").unwrap();
        assert!(super::parse_expression(&unclosed).unwrap_err().contains("expected ')'"));
    }

    #[test]
    fn limits_left_associative_ast_growth() {
        let source = std::iter::repeat("1").take(5000).collect::<Vec<_>>().join(" + ");
        let (tokens, _) = lex_with_columns(&source).unwrap();
        assert!(super::parse_expression(&tokens).unwrap_err().contains("node count exceeds safety limit"));
    }

    #[test]
    fn limits_expression_nesting() {
        let source = format!("{}1{}", "(".repeat(300), ")".repeat(300));
        let (tokens, _) = lex_with_columns(&source).unwrap();
        assert!(super::parse_expression(&tokens).unwrap_err().contains("nesting exceeds safety limit"));
    }

    #[test]
    fn rejects_oversized_source_before_character_buffer_allocation() {
        let source = " ".repeat(16 * 1024 * 1024 + 1);
        assert!(lex_with_columns(&source).unwrap_err().contains("source exceeds safety limit"));
    }

    #[test]
    fn enforces_token_limit_before_unbounded_growth() {
        let source = "x ".repeat(1_000_001);
        assert!(lex_with_columns(&source).unwrap_err().contains("token count exceeds safety limit"));
    }
}
