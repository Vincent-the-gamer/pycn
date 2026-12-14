use crate::ast::{AstNode, Comprehension, DictItem, Handler, MatchCase, Parameter, Pattern};
use crate::lexer::Token;

/// 简单递归下降 parser：词法 token -> AST，再由 ast_to_python 生成 Python 源码。
pub fn parse(tokens: &[(Token, String)]) -> AstNode {
    let mut parser = Parser { tokens, pos: 0 };
    AstNode::Program(parser.parse_program())
}

struct Parser<'a> {
    tokens: &'a [(Token, String)],
    pos: usize,
}

impl<'a> Parser<'a> {
    // ==================== token 工具 ====================

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }

    fn peek_at(&self, n: usize) -> Option<&Token> {
        self.tokens.get(self.pos + n).map(|(t, _)| t)
    }

    fn at(&self, token: &Token) -> bool {
        self.peek() == Some(token)
    }

    fn at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn bump(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn eat(&mut self, token: &Token) -> bool {
        if self.at(token) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn skip_newlines(&mut self) {
        while self.at(&Token::Newline) {
            self.bump();
        }
    }

    fn at_identifier(&self) -> bool {
        matches!(
            self.peek(),
            Some(Token::Identifier)
                | Some(Token::BuiltInFunc(_))
                | Some(Token::Match)
                | Some(Token::Case)
        )
    }

    /// 取普通名称文本（变量、参数、属性都保留中文原名）。
    fn take_name(&mut self) -> Option<String> {
        match self.tokens.get(self.pos) {
            Some((Token::Identifier, text)) => {
                self.pos += 1;
                Some(text.clone())
            }
            Some((Token::BuiltInFunc(_), text)) => {
                self.pos += 1;
                Some(text.clone())
            }
            Some((Token::Match, text)) | Some((Token::Case, text)) => {
                self.pos += 1;
                Some(text.clone())
            }
            _ => None,
        }
    }

    /// 取定义名：内置函数名在定义位置使用其 Python 名称（例如 定义 打印 -> def print）。
    fn take_defined_name(&mut self) -> Option<String> {
        match self.tokens.get(self.pos) {
            Some((Token::Identifier, text)) => {
                self.pos += 1;
                Some(text.clone())
            }
            Some((Token::BuiltInFunc(eng), _)) => {
                let name = eng.clone();
                self.pos += 1;
                Some(name)
            }
            Some((Token::Match, text)) | Some((Token::Case, text)) => {
                self.pos += 1;
                Some(text.clone())
            }
            _ => None,
        }
    }

    /// 绑定位置（参数、循环变量、别名等）使用与引用位置一致的名称：
    /// 内置函数名映射为 Python 名称，其余保留中文。
    fn take_binding_name(&mut self) -> Option<String> {
        self.take_defined_name()
    }

    fn take_parameter_name(&mut self) -> Option<String> {
        self.take_binding_name()
    }

    fn expect_colon(&mut self) -> bool {
        self.eat(&Token::Colon)
    }

    fn skip_line(&mut self) {
        while !self.at_end() && !self.at(&Token::Newline) && !self.at(&Token::Dedent) {
            self.bump();
        }
    }

    // ==================== 语句 ====================

    fn parse_program(&mut self) -> Vec<AstNode> {
        let mut stmts = Vec::new();
        while !self.at_end() {
            self.skip_newlines();
            if self.at_end() {
                break;
            }
            let before = self.pos;
            if let Some(stmt) = self.parse_stmt() {
                stmts.push(stmt);
            } else if self.pos == before {
                self.bump();
            }
            self.skip_newlines();
        }
        stmts
    }

    fn parse_block(&mut self) -> Vec<AstNode> {
        let mut body = Vec::new();
        self.skip_newlines();
        if self.eat(&Token::Indent) {
            loop {
                self.skip_newlines();
                if self.at(&Token::Dedent) || self.at_end() {
                    break;
                }
                let before = self.pos;
                if let Some(stmt) = self.parse_stmt() {
                    body.push(stmt);
                } else if self.pos == before {
                    self.bump();
                }
                self.skip_newlines();
            }
            self.eat(&Token::Dedent);
            // 空行/注释行会在 Dedent 之后补一个 Newline；跳过它，
            // 以便 else / elif / except / finally 仍能正确配对。
            self.skip_newlines();
        } else if let Some(stmt) = self.parse_stmt() {
            body.push(stmt);
            self.skip_newlines();
        }
        body
    }

    fn parse_else_block(&mut self) -> Vec<AstNode> {
        if self.eat(&Token::Else) {
            self.expect_colon();
            self.parse_block()
        } else {
            Vec::new()
        }
    }

    fn parse_stmt(&mut self) -> Option<AstNode> {
        self.skip_newlines();
        match self.peek()? {
            Token::At => self.parse_decorated(),
            Token::Async => self.parse_async_stmt(),
            Token::Import => self.parse_import(),
            Token::From => self.parse_import_from(),
            Token::Def => self.parse_def(false),
            Token::Class => self.parse_class(),
            Token::If => self.parse_if(),
            Token::For => self.parse_for(false),
            Token::While => self.parse_while(),
            Token::Try => self.parse_try(),
            Token::With => self.parse_with(false),
            Token::Match => {
                if self.is_match_statement() {
                    self.parse_match()
                } else {
                    self.parse_assignment_or_expr()
                }
            }
            Token::Return => {
                self.bump();
                if self.at(&Token::Newline)
                    || self.at(&Token::Dedent)
                    || self.at_end()
                    || self.at(&Token::Colon)
                {
                    Some(AstNode::Return(None))
                } else {
                    let value = self.parse_expr_list()?;
                    Some(AstNode::Return(Some(Box::new(value))))
                }
            }
            Token::Raise => {
                self.bump();
                if self.at(&Token::Newline) || self.at(&Token::Dedent) || self.at_end() {
                    return Some(AstNode::Raise {
                        exc: None,
                        cause: None,
                    });
                }
                let exc = self.parse_expr()?;
                let cause = if self.eat(&Token::From) {
                    Some(Box::new(self.parse_expr()?))
                } else {
                    None
                };
                Some(AstNode::Raise {
                    exc: Some(Box::new(exc)),
                    cause,
                })
            }
            Token::Assert => {
                self.bump();
                let test = self.parse_expr()?;
                let msg = if self.eat(&Token::Comma) {
                    Some(Box::new(self.parse_expr()?))
                } else {
                    None
                };
                Some(AstNode::Assert {
                    test: Box::new(test),
                    msg,
                })
            }
            Token::Del => {
                self.bump();
                let mut targets = Vec::new();
                loop {
                    targets.push(self.parse_expr()?);
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                    if self.at(&Token::Newline) || self.at(&Token::Dedent) || self.at_end() {
                        break;
                    }
                }
                Some(AstNode::Delete(targets))
            }
            Token::Global => {
                self.bump();
                self.parse_name_list().map(AstNode::Global)
            }
            Token::Nonlocal => {
                self.bump();
                self.parse_name_list().map(AstNode::Nonlocal)
            }
            Token::Break => {
                self.bump();
                Some(AstNode::Break)
            }
            Token::Continue => {
                self.bump();
                Some(AstNode::Continue)
            }
            Token::Pass => {
                self.bump();
                Some(AstNode::Pass)
            }
            Token::Indent
            | Token::Dedent
            | Token::Newline
            | Token::Elif
            | Token::Else
            | Token::Except
            | Token::Finally => Option::None,
            _ => self.parse_assignment_or_expr(),
        }
    }

    fn parse_name_list(&mut self) -> Option<Vec<String>> {
        let mut names = Vec::new();
        loop {
            names.push(self.take_binding_name()?);
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        Some(names)
    }

    fn parse_decorated(&mut self) -> Option<AstNode> {
        let mut decorators = Vec::new();
        while self.eat(&Token::At) {
            decorators.push(self.parse_expr()?);
            while self.eat(&Token::Newline) {}
        }
        let is_async = self.eat(&Token::Async);
        match self.peek()? {
            Token::Def => {
                let node = self.parse_def(is_async)?;
                if let AstNode::Def {
                    name,
                    params,
                    returns,
                    body,
                    is_async,
                } = node
                {
                    Some(AstNode::DecoratedDef {
                        decorators,
                        name,
                        params,
                        returns,
                        body,
                        is_async,
                    })
                } else {
                    Option::None
                }
            }
            Token::Class => {
                let node = self.parse_class()?;
                if let AstNode::Class { name, bases, body } = node {
                    Some(AstNode::DecoratedClass {
                        decorators,
                        name,
                        bases,
                        body,
                    })
                } else {
                    Option::None
                }
            }
            _ => Option::None,
        }
    }

    fn parse_async_stmt(&mut self) -> Option<AstNode> {
        self.bump(); // async
        match self.peek()? {
            Token::Def => self.parse_def(true),
            Token::For => self.parse_for(true),
            Token::With => self.parse_with(true),
            _ => Option::None,
        }
    }

    fn parse_import(&mut self) -> Option<AstNode> {
        self.bump(); // import
        let mut modules = Vec::new();
        loop {
            let module = self.parse_dotted_name()?;
            let alias = if self.eat(&Token::As) {
                Some(self.take_binding_name()?)
            } else {
                None
            };
            modules.push((module, alias));
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        Some(AstNode::Import { modules })
    }

    fn parse_import_from(&mut self) -> Option<AstNode> {
        self.bump(); // from
        let mut module = String::new();
        while self.eat(&Token::Dot) {
            module.push('.');
        }
        if !self.at(&Token::Import) {
            module.push_str(&self.parse_dotted_name()?);
        }
        if !self.eat(&Token::Import) {
            return Option::None;
        }

        let mut names = Vec::new();
        if self.eat(&Token::Star) {
            names.push(("*".to_string(), None));
        } else {
            let parenthesized = self.eat(&Token::LParen);
            loop {
                if parenthesized && self.at(&Token::RParen) {
                    break;
                }
                let name = self.take_binding_name()?;
                let alias = if self.eat(&Token::As) {
                    Some(self.take_binding_name()?)
                } else {
                    None
                };
                names.push((name, alias));
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
            if parenthesized {
                self.eat(&Token::RParen);
            }
        }
        Some(AstNode::ImportFrom { module, names })
    }

    fn parse_dotted_name(&mut self) -> Option<String> {
        let mut name = self.take_name()?;
        while self.eat(&Token::Dot) {
            name.push('.');
            name.push_str(&self.take_name()?);
        }
        Some(name)
    }

    fn parse_def(&mut self, is_async: bool) -> Option<AstNode> {
        self.bump(); // def
        let name = self.take_defined_name()?;
        let params = self.parse_def_params()?;
        let returns = if self.eat(&Token::Arrow) {
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        self.expect_colon();
        let body = self.parse_block();
        Some(AstNode::Def {
            name,
            params,
            returns,
            body,
            is_async,
        })
    }

    fn parse_def_params(&mut self) -> Option<Vec<Parameter>> {
        if !self.eat(&Token::LParen) {
            return Option::None;
        }
        let params = self.parse_param_list(true)?;
        self.eat(&Token::RParen);
        Some(params)
    }

    fn parse_param_list(&mut self, stop_at_rparen: bool) -> Option<Vec<Parameter>> {
        let mut params = Vec::new();
        loop {
            if stop_at_rparen {
                if self.at(&Token::RParen) || self.at_end() {
                    break;
                }
            } else if self.at(&Token::Colon) || self.at_end() {
                break;
            }

            if self.eat(&Token::Star) {
                if self.at(&Token::Comma) || self.at(&Token::RParen) || self.at(&Token::Colon) {
                    params.push(Parameter::Args(None, None));
                } else {
                    let name = self.take_parameter_name()?;
                    let annotation = if stop_at_rparen && self.eat(&Token::Colon) {
                        Some(Box::new(self.parse_expr()?))
                    } else {
                        None
                    };
                    params.push(Parameter::Args(Some(name), annotation));
                }
            } else if self.eat(&Token::Pow) {
                let name = self.take_parameter_name()?;
                let annotation = if stop_at_rparen && self.eat(&Token::Colon) {
                    Some(Box::new(self.parse_expr()?))
                } else {
                    None
                };
                params.push(Parameter::Kwargs(name, annotation));
            } else if self.eat(&Token::Slash) {
                params.push(Parameter::PosOnly);
            } else {
                let name = self.take_parameter_name()?;
                let annotation = if stop_at_rparen && self.eat(&Token::Colon) {
                    Some(Box::new(self.parse_expr()?))
                } else {
                    None
                };
                if self.eat(&Token::Equal) {
                    let value = self.parse_expr()?;
                    match annotation {
                        Some(annotation) => params.push(Parameter::AnnotatedDefault(
                            name,
                            annotation,
                            Box::new(value),
                        )),
                        None => params.push(Parameter::Default(name, Box::new(value))),
                    }
                } else if let Some(annotation) = annotation {
                    params.push(Parameter::Annotated(name, annotation));
                } else {
                    params.push(Parameter::Normal(name));
                }
            }

            if !self.eat(&Token::Comma) {
                break;
            }
        }
        Some(params)
    }

    fn parse_class(&mut self) -> Option<AstNode> {
        self.bump(); // class
        let name = self.take_defined_name()?;
        let mut bases = Vec::new();
        if self.eat(&Token::LParen) {
            bases = self.parse_call_args()?;
            self.eat(&Token::RParen);
        }
        self.expect_colon();
        let body = self.parse_block();
        Some(AstNode::Class { name, bases, body })
    }

    fn parse_if(&mut self) -> Option<AstNode> {
        self.bump(); // if
        let cond = self.parse_expr()?;
        self.expect_colon();
        let body = self.parse_block();
        let orelse = self.parse_if_tail();
        Some(AstNode::If {
            cond: Box::new(cond),
            body,
            orelse,
        })
    }

    fn parse_if_tail(&mut self) -> Vec<AstNode> {
        if self.eat(&Token::Elif) {
            let cond = match self.parse_expr() {
                Some(c) => c,
                None => return Vec::new(),
            };
            self.expect_colon();
            let body = self.parse_block();
            let orelse = self.parse_if_tail();
            vec![AstNode::If {
                cond: Box::new(cond),
                body,
                orelse,
            }]
        } else if self.eat(&Token::Else) {
            self.expect_colon();
            self.parse_block()
        } else {
            Vec::new()
        }
    }

    fn parse_for(&mut self, is_async: bool) -> Option<AstNode> {
        self.bump(); // for
        let var = self.parse_target_names()?;
        if !self.eat(&Token::In) {
            return Option::None;
        }
        let iter = self.parse_expr_list()?;
        self.expect_colon();
        let body = self.parse_block();
        let orelse = self.parse_else_block();
        Some(AstNode::For {
            var,
            iter: Box::new(iter),
            body,
            orelse,
            is_async,
        })
    }

    fn parse_target_names(&mut self) -> Option<String> {
        let mut parts = Vec::new();
        loop {
            if self.eat(&Token::Star) {
                let inner = self.parse_target_names()?;
                parts.push(format!("*{}", inner));
            } else if self.eat(&Token::LParen) {
                let inner = self.parse_target_names()?;
                self.eat(&Token::RParen);
                parts.push(format!("({})", inner));
            } else if self.eat(&Token::LBracket) {
                let inner = self.parse_target_names()?;
                self.eat(&Token::RBracket);
                parts.push(format!("[{}]", inner));
            } else {
                parts.push(self.take_binding_name()?);
            }

            if self.eat(&Token::Comma) {
                if self.at(&Token::In) {
                    break;
                }
                continue;
            }
            break;
        }
        if parts.len() == 1 {
            parts.pop()
        } else {
            Some(parts.join(", "))
        }
    }

    fn parse_while(&mut self) -> Option<AstNode> {
        self.bump(); // while
        let cond = self.parse_expr()?;
        self.expect_colon();
        let body = self.parse_block();
        let orelse = self.parse_else_block();
        Some(AstNode::While {
            cond: Box::new(cond),
            body,
            orelse,
        })
    }

    fn parse_try(&mut self) -> Option<AstNode> {
        self.bump(); // try
        self.expect_colon();
        let body = self.parse_block();

        let mut handlers = Vec::new();
        while self.eat(&Token::Except) {
            let exc = if self.at(&Token::Colon) {
                None
            } else {
                Some(self.parse_expr()?)
            };
            let name = if self.eat(&Token::As) {
                Some(self.take_binding_name()?)
            } else {
                None
            };
            self.expect_colon();
            let hbody = self.parse_block();
            handlers.push(Handler {
                exc,
                name,
                body: hbody,
            });
        }

        let orelse = self.parse_else_block();
        let finalbody = if self.eat(&Token::Finally) {
            self.expect_colon();
            self.parse_block()
        } else {
            Vec::new()
        };

        if handlers.is_empty() && finalbody.is_empty() {
            return Option::None;
        }
        Some(AstNode::Try {
            body,
            handlers,
            orelse,
            finalbody,
        })
    }

    fn parse_with(&mut self, is_async: bool) -> Option<AstNode> {
        self.bump(); // with
        let mut items = Vec::new();
        loop {
            let context = self.parse_expr()?;
            let target = if self.eat(&Token::As) {
                Some(self.parse_binding_target()?)
            } else {
                None
            };
            items.push((context, target));
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        self.expect_colon();
        let body = self.parse_block();
        Some(AstNode::With {
            items,
            body,
            is_async,
        })
    }

    fn parse_binding_target(&mut self) -> Option<String> {
        if self.eat(&Token::LParen) {
            let inner = self.parse_target_names()?;
            self.eat(&Token::RParen);
            Some(format!("({})", inner))
        } else if self.eat(&Token::LBracket) {
            let inner = self.parse_target_names()?;
            self.eat(&Token::RBracket);
            Some(format!("[{}]", inner))
        } else {
            self.take_binding_name()
        }
    }

    /// `match` / `case` 是软关键字：只有后面出现顶层冒号、且不是赋值/属性访问/
    /// 调用时，才把 `match` 当作语句。这样 `re.match`、`match = 1` 仍可用。
    fn is_match_statement(&self) -> bool {
        if !self.at(&Token::Match) {
            return false;
        }
        // `match: 类型` 是变量注解，不是 match 语句
        if self.peek_at(1) == Some(&Token::Colon) {
            return false;
        }
        let mut depth = 0i32;
        let mut index = self.pos + 1;
        while let Some((token, _)) = self.tokens.get(index) {
            match token {
                Token::LParen | Token::LBracket | Token::LBrace => depth += 1,
                Token::RParen | Token::RBracket | Token::RBrace => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                Token::Colon if depth == 0 => return true,
                Token::Equal
                | Token::Walrus
                | Token::PlusEqual
                | Token::MinusEqual
                | Token::StarEqual
                | Token::SlashEqual
                | Token::FloorDivEqual
                | Token::ModEqual
                | Token::PowEqual
                | Token::BitwiseAndEqual
                | Token::BitwiseOrEqual
                | Token::BitwiseXorEqual
                | Token::LeftShiftEqual
                | Token::RightShiftEqual
                | Token::Dot
                | Token::Newline
                | Token::Dedent
                    if depth == 0 =>
                {
                    return false;
                }
                _ => {}
            }
            index += 1;
        }
        false
    }

    fn parse_match(&mut self) -> Option<AstNode> {
        self.bump(); // match
        let subject = self.parse_expr_list()?;
        self.expect_colon();
        self.skip_newlines();
        if !self.eat(&Token::Indent) {
            return Option::None;
        }

        let mut cases = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&Token::Dedent) || self.at_end() {
                break;
            }
            if !self.at(&Token::Case) {
                self.skip_line();
                continue;
            }
            self.bump();
            let pattern = self.parse_case_pattern()?;
            let guard = if self.eat(&Token::If) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect_colon();
            let body = self.parse_block();
            cases.push(MatchCase {
                pattern,
                guard,
                body,
            });
        }
        self.eat(&Token::Dedent);
        Some(AstNode::Match {
            subject: Box::new(subject),
            cases,
        })
    }

    // ==================== 模式匹配 ====================

    /// case 顶层模式允许无括号的序列模式：`情况 x, y:`。
    fn parse_case_pattern(&mut self) -> Option<Pattern> {
        let mut patterns = vec![self.parse_pattern()?];
        let mut trailing_comma = false;
        while self.eat(&Token::Comma) {
            if self.at(&Token::Colon) {
                trailing_comma = true;
                break;
            }
            patterns.push(self.parse_pattern()?);
        }
        if patterns.len() == 1 && !trailing_comma {
            patterns.pop()
        } else {
            Some(Pattern::Sequence(patterns))
        }
    }

    fn parse_pattern(&mut self) -> Option<Pattern> {
        let mut pattern = self.parse_or_pattern()?;
        if self.eat(&Token::As) {
            let name = self.take_binding_name()?;
            pattern = Pattern::As(Box::new(pattern), name);
        }
        Some(pattern)
    }

    fn parse_or_pattern(&mut self) -> Option<Pattern> {
        let mut patterns = vec![self.parse_closed_pattern()?];
        while self.at(&Token::BitwiseOr) || self.at(&Token::Or) {
            self.bump();
            patterns.push(self.parse_closed_pattern()?);
        }
        if patterns.len() == 1 {
            patterns.pop()
        } else {
            Some(Pattern::Or(patterns))
        }
    }

    fn parse_closed_pattern(&mut self) -> Option<Pattern> {
        match self.peek()? {
            Token::Star => {
                self.bump();
                Some(Pattern::Star(self.take_name()?))
            }
            Token::Integer
            | Token::Float
            | Token::String
            | Token::True
            | Token::False
            | Token::None => Some(Pattern::Literal(self.parse_expr()?)),
            Token::Minus | Token::Plus => Some(Pattern::Literal(self.parse_expr()?)),
            Token::LParen => {
                self.bump();
                let mut items = Vec::new();
                let mut trailing_comma = false;
                while !self.at(&Token::RParen) && !self.at_end() {
                    items.push(self.parse_pattern()?);
                    if self.eat(&Token::Comma) {
                        if self.at(&Token::RParen) {
                            trailing_comma = true;
                        }
                        continue;
                    }
                    break;
                }
                self.eat(&Token::RParen);
                if items.len() == 1 && !trailing_comma {
                    // 括号仅用于分组，不改变模式语义
                    items.pop()
                } else {
                    Some(Pattern::Sequence(items))
                }
            }
            Token::LBracket => {
                self.bump();
                let mut items = Vec::new();
                while !self.at(&Token::RBracket) && !self.at_end() {
                    items.push(self.parse_pattern()?);
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                }
                self.eat(&Token::RBracket);
                Some(Pattern::Sequence(items))
            }
            Token::LBrace => {
                self.bump();
                let mut entries = Vec::new();
                let mut rest = None;
                while !self.at(&Token::RBrace) && !self.at_end() {
                    if self.eat(&Token::Pow) {
                        rest = Some(self.take_name()?);
                    } else {
                        let key = self.parse_expr()?;
                        self.eat(&Token::Colon);
                        let value = self.parse_pattern()?;
                        entries.push((key, value));
                    }
                    if !self.eat(&Token::Comma) {
                        break;
                    }
                }
                self.eat(&Token::RBrace);
                Some(Pattern::Mapping(entries, rest))
            }
            Token::Identifier | Token::BuiltInFunc(_) | Token::Match | Token::Case => {
                let name = self.take_binding_name()?;
                if name == "_" {
                    return Some(Pattern::Wildcard);
                }
                if self.at(&Token::Dot) {
                    let mut dotted = name;
                    while self.eat(&Token::Dot) {
                        dotted.push('.');
                        dotted.push_str(&self.take_name()?);
                    }
                    return Some(Pattern::Value(dotted));
                }
                if self.eat(&Token::LParen) {
                    let mut positional = Vec::new();
                    let mut keywords = Vec::new();
                    while !self.at(&Token::RParen) && !self.at_end() {
                        let is_keyword =
                            self.at_identifier() && self.peek_at(1) == Some(&Token::Equal);
                        if is_keyword {
                            let key = self.take_name()?;
                            self.eat(&Token::Equal);
                            keywords.push((key, self.parse_pattern()?));
                        } else {
                            positional.push(self.parse_pattern()?);
                        }
                        if !self.eat(&Token::Comma) {
                            break;
                        }
                    }
                    self.eat(&Token::RParen);
                    Some(Pattern::Class {
                        name,
                        positional,
                        keywords,
                    })
                } else {
                    Some(Pattern::Capture(name))
                }
            }
            _ => Option::None,
        }
    }

    // ==================== 赋值 ====================

    fn parse_assignment_or_expr(&mut self) -> Option<AstNode> {
        let start = self.pos;

        if let Some(targets) = self.try_parse_target_list() {
            if let Some(op) = self.take_aug_op() {
                if targets.len() == 1 {
                    let value = self.parse_expr()?;
                    let target = targets.into_iter().next()?;
                    return Some(AstNode::AugAssign {
                        target: Box::new(target),
                        op,
                        value: Box::new(value),
                    });
                }
                self.pos = start;
            } else if self.eat(&Token::Equal) {
                let mut values = vec![self.parse_assignment_value()?];
                let mut trailing_comma = false;
                while self.eat(&Token::Comma) {
                    if self.at(&Token::Newline) || self.at(&Token::Dedent) || self.at_end() {
                        trailing_comma = true;
                        break;
                    }
                    values.push(self.parse_expr()?);
                }
                if trailing_comma && values.len() == 1 {
                    values = vec![AstNode::Tuple(values)];
                }

                if targets.len() == 1 && values.len() == 1 {
                    let target = targets.into_iter().next()?;
                    let value = values.into_iter().next()?;
                    return Some(AstNode::Assign {
                        target: Box::new(target),
                        value: Box::new(value),
                    });
                }
                return Some(AstNode::MultiAssign { targets, values });
            } else {
                self.pos = start;
            }
        } else {
            self.pos = start;
        }

        let expr = self.parse_expr()?;
        if let Some(op) = self.take_aug_op() {
            let value = self.parse_expr()?;
            return Some(AstNode::AugAssign {
                target: Box::new(expr),
                op,
                value: Box::new(value),
            });
        }
        if self.eat(&Token::Colon) {
            let annotation = self.parse_expr()?;
            let value = if self.eat(&Token::Equal) {
                Some(Box::new(self.parse_assignment_value()?))
            } else {
                None
            };
            return Some(AstNode::AnnAssign {
                target: Box::new(expr),
                annotation: Box::new(annotation),
                value,
            });
        }
        if self.eat(&Token::Equal) {
            let value = self.parse_assignment_value()?;
            return Some(AstNode::Assign {
                target: Box::new(expr),
                value: Box::new(value),
            });
        }
        Some(AstNode::ExprStmt(Box::new(expr)))
    }

    fn try_parse_target_list(&mut self) -> Option<Vec<AstNode>> {
        let mut targets = Vec::new();
        let mut trailing_comma = false;
        loop {
            if self.eat(&Token::Star) {
                let expr = self.parse_expr()?;
                targets.push(AstNode::StarredArg(Box::new(expr)));
            } else {
                targets.push(self.parse_expr()?);
            }
            if self.eat(&Token::Comma) {
                if self.at(&Token::Equal)
                    || self.at(&Token::Newline)
                    || self.at(&Token::Dedent)
                    || self.at_end()
                {
                    trailing_comma = true;
                    break;
                }
                continue;
            }
            break;
        }
        if trailing_comma && targets.len() == 1 {
            targets = vec![AstNode::Tuple(targets)];
        }
        Some(targets)
    }

    fn parse_assignment_value(&mut self) -> Option<AstNode> {
        let value = self.parse_expr()?;
        if self.eat(&Token::Equal) {
            let rhs = self.parse_assignment_value()?;
            return Some(AstNode::Assign {
                target: Box::new(value),
                value: Box::new(rhs),
            });
        }
        Some(value)
    }

    fn take_aug_op(&mut self) -> Option<String> {
        let op = match self.peek()? {
            Token::PlusEqual => "+=",
            Token::MinusEqual => "-=",
            Token::StarEqual => "*=",
            Token::SlashEqual => "/=",
            Token::FloorDivEqual => "//=",
            Token::ModEqual => "%=",
            Token::PowEqual => "**=",
            Token::BitwiseAndEqual => "&=",
            Token::BitwiseOrEqual => "|=",
            Token::BitwiseXorEqual => "^=",
            Token::LeftShiftEqual => "<<=",
            Token::RightShiftEqual => ">>=",
            _ => return Option::None,
        };
        self.bump();
        Some(op.to_string())
    }

    // ==================== 表达式 ====================

    /// 解析逗号分隔的表达式列表：`返回 一, 二`、`产出 一, 二`、
    /// `迭代 x 在 甲, 乙` 等位置使用。只有一个表达式时原样返回。
    fn parse_expr_list(&mut self) -> Option<AstNode> {
        let first = if self.eat(&Token::Star) {
            AstNode::StarredArg(Box::new(self.parse_expr()?))
        } else {
            self.parse_expr()?
        };
        let mut items = vec![first];
        let mut trailing_comma = false;
        while self.eat(&Token::Comma) {
            if self.at(&Token::Newline)
                || self.at(&Token::Dedent)
                || self.at(&Token::Colon)
                || self.at(&Token::RParen)
                || self.at(&Token::RBracket)
                || self.at(&Token::RBrace)
                || self.at_end()
            {
                trailing_comma = true;
                break;
            }
            if self.eat(&Token::Star) {
                items.push(AstNode::StarredArg(Box::new(self.parse_expr()?)));
            } else {
                items.push(self.parse_expr()?);
            }
        }
        if items.len() == 1 && !trailing_comma {
            items.pop()
        } else {
            Some(AstNode::Tuple(items))
        }
    }

    /// 与 parse_expr_list 类似，但元素使用 parse_or：用于推导式的
    /// `for x in ... if ...`，避免把 `如果` 误当成三元表达式。
    fn parse_or_list(&mut self) -> Option<AstNode> {
        let first = if self.eat(&Token::Star) {
            AstNode::StarredArg(Box::new(self.parse_or()?))
        } else {
            self.parse_or()?
        };
        let mut items = vec![first];
        let mut trailing_comma = false;
        while self.eat(&Token::Comma) {
            if self.at(&Token::Newline)
                || self.at(&Token::Dedent)
                || self.at(&Token::Colon)
                || self.at(&Token::RParen)
                || self.at(&Token::RBracket)
                || self.at(&Token::RBrace)
                || self.at_end()
            {
                trailing_comma = true;
                break;
            }
            if self.eat(&Token::Star) {
                items.push(AstNode::StarredArg(Box::new(self.parse_or()?)));
            } else {
                items.push(self.parse_or()?);
            }
        }
        if items.len() == 1 && !trailing_comma {
            items.pop()
        } else {
            Some(AstNode::Tuple(items))
        }
    }

    fn parse_expr(&mut self) -> Option<AstNode> {
        if self.eat(&Token::Yield) {
            if self.eat(&Token::From) {
                let value = self.parse_expr()?;
                return Some(AstNode::YieldFrom(Box::new(value)));
            }
            if self.at(&Token::Newline)
                || self.at(&Token::Dedent)
                || self.at(&Token::RParen)
                || self.at(&Token::RBracket)
                || self.at(&Token::RBrace)
                || self.at(&Token::Comma)
                || self.at(&Token::Colon)
                || self.at_end()
            {
                return Some(AstNode::Yield(None));
            }
            let value = self.parse_expr_list()?;
            return Some(AstNode::Yield(Some(Box::new(value))));
        }

        if self.eat(&Token::Lambda) {
            let params = self.parse_param_list(false)?;
            if !self.expect_colon() {
                return Option::None;
            }
            let body = self.parse_expr()?;
            return Some(AstNode::Lambda {
                params,
                body: Box::new(body),
            });
        }

        let body = self.parse_or()?;
        let mut node = if self.eat(&Token::If) {
            let cond = self.parse_or()?;
            if !self.eat(&Token::Else) {
                return Option::None;
            }
            let orelse = self.parse_expr()?;
            AstNode::Conditional {
                cond: Box::new(cond),
                body: Box::new(body),
                orelse: Box::new(orelse),
            }
        } else {
            body
        };

        if self.eat(&Token::Walrus) {
            let value = self.parse_expr()?;
            let AstNode::Identifier(name) = node else {
                return Option::None;
            };
            node = AstNode::NamedExpr {
                target: Box::new(AstNode::Identifier(name)),
                value: Box::new(value),
            };
        }
        Some(node)
    }

    fn parse_or(&mut self) -> Option<AstNode> {
        let mut node = self.parse_and()?;
        while self.eat(&Token::Or) {
            let right = self.parse_and()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: "or".to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_and(&mut self) -> Option<AstNode> {
        let mut node = self.parse_not()?;
        while self.eat(&Token::And) {
            let right = self.parse_not()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: "and".to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_not(&mut self) -> Option<AstNode> {
        if self.eat(&Token::Not) {
            let expr = self.parse_not()?;
            return Some(AstNode::UnaryOp {
                op: "not".to_string(),
                expr: Box::new(expr),
            });
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> Option<AstNode> {
        let left = self.parse_bitwise_or()?;
        let mut ops = Vec::new();
        let mut comparators = Vec::new();

        loop {
            let op = match self.peek() {
                Some(Token::DoubleEqual) => "==",
                Some(Token::NotEqual) => "!=",
                Some(Token::Less) => "<",
                Some(Token::LessEqual) => "<=",
                Some(Token::Greater) => ">",
                Some(Token::GreaterEqual) => ">=",
                Some(Token::In) => "in",
                Some(Token::IsNot) => "is not",
                Some(Token::NotIn) => "not in",
                Some(Token::Is) => "is",
                Some(Token::Not) => {
                    // 英文写法 not in
                    if self.peek_at(1) == Some(&Token::In) {
                        self.bump();
                        self.bump();
                        ops.push("not in".to_string());
                        comparators.push(self.parse_bitwise_or()?);
                        continue;
                    }
                    break;
                }
                _ => break,
            };

            if self.at(&Token::Is) {
                self.bump();
                if self.eat(&Token::Not) {
                    ops.push("is not".to_string());
                } else {
                    ops.push("is".to_string());
                }
            } else {
                self.bump();
                ops.push(op.to_string());
            }
            comparators.push(self.parse_bitwise_or()?);
        }

        if ops.is_empty() {
            Some(left)
        } else {
            Some(AstNode::Compare {
                left: Box::new(left),
                ops,
                comparators,
            })
        }
    }

    fn parse_bitwise_or(&mut self) -> Option<AstNode> {
        let mut node = self.parse_bitwise_xor()?;
        while self.eat(&Token::BitwiseOr) {
            let right = self.parse_bitwise_xor()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: "|".to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_bitwise_xor(&mut self) -> Option<AstNode> {
        let mut node = self.parse_bitwise_and()?;
        while self.eat(&Token::BitwiseXor) {
            let right = self.parse_bitwise_and()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: "^".to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_bitwise_and(&mut self) -> Option<AstNode> {
        let mut node = self.parse_shift()?;
        while self.eat(&Token::BitwiseAnd) {
            let right = self.parse_shift()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: "&".to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_shift(&mut self) -> Option<AstNode> {
        let mut node = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Token::LeftShift) => "<<",
                Some(Token::RightShift) => ">>",
                _ => break,
            };
            self.bump();
            let right = self.parse_add()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_add(&mut self) -> Option<AstNode> {
        let mut node = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => "+",
                Some(Token::Minus) => "-",
                _ => break,
            };
            self.bump();
            let right = self.parse_mul()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_mul(&mut self) -> Option<AstNode> {
        let mut node = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => "*",
                Some(Token::Slash) => "/",
                Some(Token::FloorDiv) => "//",
                Some(Token::Mod) => "%",
                Some(Token::At) => "@",
                _ => break,
            };
            self.bump();
            let right = self.parse_unary()?;
            node = AstNode::BinaryOp {
                left: Box::new(node),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Some(node)
    }

    fn parse_unary(&mut self) -> Option<AstNode> {
        if self.eat(&Token::Await) {
            let expr = self.parse_unary()?;
            return Some(AstNode::Await(Box::new(expr)));
        }
        let op = match self.peek() {
            Some(Token::Plus) => "+",
            Some(Token::Minus) => "-",
            Some(Token::BitwiseNot) => "~",
            _ => return self.parse_pow(),
        };
        self.bump();
        let expr = self.parse_unary()?;
        Some(AstNode::UnaryOp {
            op: op.to_string(),
            expr: Box::new(expr),
        })
    }

    fn parse_pow(&mut self) -> Option<AstNode> {
        let node = self.parse_postfix()?;
        if self.eat(&Token::Pow) {
            let right = self.parse_unary()?;
            return Some(AstNode::BinaryOp {
                left: Box::new(node),
                op: "**".to_string(),
                right: Box::new(right),
            });
        }
        Some(node)
    }

    fn parse_postfix(&mut self) -> Option<AstNode> {
        let mut node = self.parse_primary()?;
        loop {
            let Some(token) = self.peek() else { break };
            match token {
                Token::Dot => {
                    self.bump();
                    let attr = self.take_name()?;
                    node = AstNode::Attribute {
                        value: Box::new(node),
                        attr,
                    };
                }
                Token::LBracket => {
                    self.bump();
                    let start = if self.at(&Token::Colon) || self.at(&Token::RBracket) {
                        None
                    } else {
                        Some(self.parse_expr()?)
                    };

                    if self.eat(&Token::Colon) {
                        let end = if self.at(&Token::Colon) || self.at(&Token::RBracket) {
                            None
                        } else {
                            Some(self.parse_expr()?)
                        };
                        let step = if self.eat(&Token::Colon) {
                            if self.at(&Token::RBracket) {
                                None
                            } else {
                                Some(self.parse_expr()?)
                            }
                        } else {
                            None
                        };
                        self.eat(&Token::RBracket);
                        node = AstNode::Slice {
                            value: Box::new(node),
                            start: start.map(Box::new),
                            end: end.map(Box::new),
                            step: step.map(Box::new),
                        };
                    } else {
                        let mut items = vec![start?];
                        let mut trailing_comma = false;
                        while self.eat(&Token::Comma) {
                            if self.at(&Token::RBracket) {
                                trailing_comma = true;
                                break;
                            }
                            items.push(self.parse_expr()?);
                        }
                        self.eat(&Token::RBracket);
                        let index = if items.len() == 1 && !trailing_comma {
                            items.pop()?
                        } else {
                            AstNode::Tuple(items)
                        };
                        node = AstNode::Index {
                            value: Box::new(node),
                            index: Box::new(index),
                        };
                    }
                }
                Token::LParen => {
                    self.bump();
                    let args = self.parse_call_args()?;
                    self.eat(&Token::RParen);
                    node = AstNode::Call {
                        func: Box::new(node),
                        args,
                    };
                }
                _ => break,
            }
        }
        Some(node)
    }

    fn parse_call_args(&mut self) -> Option<Vec<AstNode>> {
        let mut args = Vec::new();
        while !self.at(&Token::RParen) && !self.at_end() {
            if self.eat(&Token::Pow) {
                let value = self.parse_expr()?;
                args.push(AstNode::DoubleStarredArg(Box::new(value)));
            } else if self.eat(&Token::Star) {
                let value = self.parse_expr()?;
                args.push(AstNode::StarredArg(Box::new(value)));
            } else if self.at_identifier() && self.peek_at(1) == Some(&Token::Equal) {
                let name = self.take_binding_name()?;
                self.bump(); // =
                let value = self.parse_expr()?;
                args.push(AstNode::KeywordArg {
                    name,
                    value: Box::new(value),
                });
            } else {
                let expr = self.parse_expr()?;
                if self.at(&Token::For) || self.at(&Token::Async) {
                    let generators = self.parse_comp_clauses()?;
                    args.push(AstNode::GeneratorComp {
                        expr: Box::new(expr),
                        generators,
                    });
                } else {
                    args.push(expr);
                }
            }

            if !self.eat(&Token::Comma) {
                break;
            }
        }
        Some(args)
    }

    fn parse_comp_clauses(&mut self) -> Option<Vec<Comprehension>> {
        let mut generators = Vec::new();
        loop {
            let is_async = self.eat(&Token::Async);
            if !self.eat(&Token::For) {
                if is_async {
                    return Option::None;
                }
                break;
            }
            let target = self.parse_target_names()?;
            if !self.eat(&Token::In) {
                return Option::None;
            }
            let iter = self.parse_or_list()?;
            let mut ifs = Vec::new();
            while self.eat(&Token::If) {
                ifs.push(self.parse_or()?);
            }
            generators.push(Comprehension {
                target,
                iter,
                ifs,
                is_async,
            });
        }
        if generators.is_empty() {
            Option::None
        } else {
            Some(generators)
        }
    }

    fn parse_primary(&mut self) -> Option<AstNode> {
        match self.tokens.get(self.pos)? {
            (Token::BuiltInFunc(name), _) => {
                let node = AstNode::Identifier(name.clone());
                self.bump();
                self.parse_postfix_tail(node)
            }
            (Token::Identifier, text) | (Token::Match, text) | (Token::Case, text) => {
                let node = AstNode::Identifier(text.clone());
                self.bump();
                self.parse_postfix_tail(node)
            }
            (Token::Integer, n) => {
                self.bump();
                Some(AstNode::Integer(n.clone()))
            }
            (Token::Float, n) => {
                self.bump();
                Some(AstNode::Float(n.clone()))
            }
            (Token::Complex, n) => {
                self.bump();
                Some(AstNode::Complex(n.clone()))
            }
            (Token::Ellipsis, _) => {
                self.bump();
                Some(AstNode::Ellipsis)
            }
            (Token::String, s) => {
                let mut text = s.clone();
                self.bump();
                // Python 相邻字符串字面量会自动拼接
                loop {
                    match self.tokens.get(self.pos) {
                        Some((Token::String, extra)) => {
                            let extra = extra.clone();
                            self.bump();
                            text.push(' ');
                            text.push_str(&extra);
                        }
                        _ => break,
                    }
                }
                Some(AstNode::String(text))
            }
            (Token::True, _) => {
                self.bump();
                Some(AstNode::Bool(true))
            }
            (Token::False, _) => {
                self.bump();
                Some(AstNode::Bool(false))
            }
            (Token::None, _) => {
                self.bump();
                Some(AstNode::None)
            }
            (Token::LBracket, _) => self.parse_list_literal(),
            (Token::LBrace, _) => self.parse_brace_literal(),
            (Token::LParen, _) => self.parse_paren_literal(),
            _ => Option::None,
        }
    }

    /// parse_primary 已经消费了标识符，这里继续处理 .attr / [index] / (args)。
    fn parse_postfix_tail(&mut self, mut node: AstNode) -> Option<AstNode> {
        loop {
            let Some(token) = self.peek() else { break };
            match token {
                Token::Dot => {
                    self.bump();
                    let attr = self.take_name()?;
                    node = AstNode::Attribute {
                        value: Box::new(node),
                        attr,
                    };
                }
                Token::LBracket => {
                    self.bump();
                    let start = if self.at(&Token::Colon) || self.at(&Token::RBracket) {
                        None
                    } else {
                        Some(self.parse_expr()?)
                    };

                    if self.eat(&Token::Colon) {
                        let end = if self.at(&Token::Colon) || self.at(&Token::RBracket) {
                            None
                        } else {
                            Some(self.parse_expr()?)
                        };
                        let step = if self.eat(&Token::Colon) {
                            if self.at(&Token::RBracket) {
                                None
                            } else {
                                Some(self.parse_expr()?)
                            }
                        } else {
                            None
                        };
                        self.eat(&Token::RBracket);
                        node = AstNode::Slice {
                            value: Box::new(node),
                            start: start.map(Box::new),
                            end: end.map(Box::new),
                            step: step.map(Box::new),
                        };
                    } else {
                        let mut items = vec![start?];
                        let mut trailing_comma = false;
                        while self.eat(&Token::Comma) {
                            if self.at(&Token::RBracket) {
                                trailing_comma = true;
                                break;
                            }
                            items.push(self.parse_expr()?);
                        }
                        self.eat(&Token::RBracket);
                        let index = if items.len() == 1 && !trailing_comma {
                            items.pop()?
                        } else {
                            AstNode::Tuple(items)
                        };
                        node = AstNode::Index {
                            value: Box::new(node),
                            index: Box::new(index),
                        };
                    }
                }
                Token::LParen => {
                    self.bump();
                    let args = self.parse_call_args()?;
                    self.eat(&Token::RParen);
                    node = AstNode::Call {
                        func: Box::new(node),
                        args,
                    };
                }
                _ => break,
            }
        }
        Some(node)
    }

    fn parse_list_literal(&mut self) -> Option<AstNode> {
        self.bump(); // [
        if self.eat(&Token::RBracket) {
            return Some(AstNode::List(Vec::new()));
        }
        let first = if self.eat(&Token::Star) {
            AstNode::StarredArg(Box::new(self.parse_expr()?))
        } else {
            self.parse_expr()?
        };

        if self.at(&Token::For) || self.at(&Token::Async) {
            let generators = self.parse_comp_clauses()?;
            self.eat(&Token::RBracket);
            return Some(AstNode::ListComp {
                expr: Box::new(first),
                generators,
            });
        }

        let mut items = vec![first];
        while self.eat(&Token::Comma) {
            if self.at(&Token::RBracket) {
                break;
            }
            if self.eat(&Token::Star) {
                items.push(AstNode::StarredArg(Box::new(self.parse_expr()?)));
            } else {
                items.push(self.parse_expr()?);
            }
        }
        self.eat(&Token::RBracket);
        Some(AstNode::List(items))
    }

    fn parse_brace_literal(&mut self) -> Option<AstNode> {
        self.bump(); // {
        if self.eat(&Token::RBrace) {
            return Some(AstNode::Dict(Vec::new()));
        }

        // 字典展开 {**mapping, ...}
        if self.eat(&Token::Pow) {
            let mut entries = vec![DictItem::Unpack(self.parse_expr()?)];
            while self.eat(&Token::Comma) {
                if self.at(&Token::RBrace) {
                    break;
                }
                if self.eat(&Token::Pow) {
                    entries.push(DictItem::Unpack(self.parse_expr()?));
                } else {
                    let key = self.parse_expr()?;
                    self.eat(&Token::Colon);
                    let value = self.parse_expr()?;
                    entries.push(DictItem::Pair(key, value));
                }
            }
            self.eat(&Token::RBrace);
            return Some(AstNode::Dict(entries));
        }

        let first = if self.eat(&Token::Star) {
            AstNode::StarredArg(Box::new(self.parse_expr()?))
        } else {
            self.parse_expr()?
        };

        if self.eat(&Token::Colon) {
            let value = self.parse_expr()?;
            if self.at(&Token::For) || self.at(&Token::Async) {
                let generators = self.parse_comp_clauses()?;
                self.eat(&Token::RBrace);
                return Some(AstNode::DictComp {
                    key: Box::new(first),
                    value: Box::new(value),
                    generators,
                });
            }
            let mut entries = vec![DictItem::Pair(first, value)];
            while self.eat(&Token::Comma) {
                if self.at(&Token::RBrace) {
                    break;
                }
                if self.eat(&Token::Pow) {
                    entries.push(DictItem::Unpack(self.parse_expr()?));
                } else {
                    let key = self.parse_expr()?;
                    self.eat(&Token::Colon);
                    let value = self.parse_expr()?;
                    entries.push(DictItem::Pair(key, value));
                }
            }
            self.eat(&Token::RBrace);
            return Some(AstNode::Dict(entries));
        }

        if self.at(&Token::For) || self.at(&Token::Async) {
            let generators = self.parse_comp_clauses()?;
            self.eat(&Token::RBrace);
            return Some(AstNode::SetComp {
                expr: Box::new(first),
                generators,
            });
        }

        let mut items = vec![first];
        while self.eat(&Token::Comma) {
            if self.at(&Token::RBrace) {
                break;
            }
            if self.eat(&Token::Star) {
                items.push(AstNode::StarredArg(Box::new(self.parse_expr()?)));
            } else {
                items.push(self.parse_expr()?);
            }
        }
        self.eat(&Token::RBrace);
        Some(AstNode::Set(items))
    }

    fn parse_paren_literal(&mut self) -> Option<AstNode> {
        self.bump(); // (
        if self.eat(&Token::RParen) {
            return Some(AstNode::Tuple(Vec::new()));
        }
        let first = if self.eat(&Token::Star) {
            AstNode::StarredArg(Box::new(self.parse_expr()?))
        } else {
            self.parse_expr()?
        };

        if self.at(&Token::For) || self.at(&Token::Async) {
            let generators = self.parse_comp_clauses()?;
            self.eat(&Token::RParen);
            return Some(AstNode::GeneratorComp {
                expr: Box::new(first),
                generators,
            });
        }

        if self.eat(&Token::Comma) {
            let mut items = vec![first];
            while !self.at(&Token::RParen) && !self.at_end() {
                if self.eat(&Token::Star) {
                    items.push(AstNode::StarredArg(Box::new(self.parse_expr()?)));
                } else {
                    items.push(self.parse_expr()?);
                }
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
            self.eat(&Token::RParen);
            return Some(AstNode::Tuple(items));
        }

        self.eat(&Token::RParen);
        Some(AstNode::Paren(Box::new(first)))
    }
}

// ==================== AST -> Python ====================

fn indent_str(n: usize) -> String {
    "    ".repeat(n)
}

fn render_params(params: &[Parameter]) -> String {
    params
        .iter()
        .map(|param| match param {
            Parameter::Normal(name) => name.clone(),
            Parameter::Default(name, value) => {
                format!("{}={}", name, ast_to_python(value, 0))
            }
            Parameter::Annotated(name, annotation) => {
                format!("{}: {}", name, ast_to_python(annotation, 0))
            }
            Parameter::AnnotatedDefault(name, annotation, value) => format!(
                "{}: {}={}",
                name,
                ast_to_python(annotation, 0),
                ast_to_python(value, 0)
            ),
            Parameter::Args(Some(name), annotation) => match annotation {
                Some(annotation) => format!("*{}: {}", name, ast_to_python(annotation, 0)),
                None => format!("*{}", name),
            },
            Parameter::Args(None, _) => "*".to_string(),
            Parameter::Kwargs(name, annotation) => match annotation {
                Some(annotation) => format!("**{}: {}", name, ast_to_python(annotation, 0)),
                None => format!("**{}", name),
            },
            Parameter::PosOnly => "/".to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_body(body: &[AstNode], indent: usize) -> String {
    if body.is_empty() {
        format!("{}pass", indent_str(indent))
    } else {
        body.iter()
            .map(|stmt| ast_to_python(stmt, indent))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn render_comp(generators: &[Comprehension]) -> String {
    let mut out = String::new();
    for (index, generator) in generators.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        if generator.is_async {
            out.push_str("async ");
        }
        out.push_str(&format!(
            "for {} in {}",
            generator.target,
            ast_to_python(&generator.iter, 0)
        ));
        for cond in &generator.ifs {
            out.push_str(&format!(" if {}", ast_to_python(cond, 0)));
        }
    }
    out
}

/// 属性访问中的中文方法名 -> Python 方法名。
fn translate_method(method: &str) -> &str {
    match method {
        // 列表
        "添加" => "append",
        "插入" => "insert",
        "移除" => "remove",
        "弹出" => "pop",
        "清空" => "clear",
        "复制" => "copy",
        "计数" => "count",
        "扩展" => "extend",
        "索引" => "index",
        "反转" => "reverse",
        "排序" => "sort",
        // 字典
        "获取" => "get",
        "键" => "keys",
        "值" => "values",
        "项" => "items",
        "更新" => "update",
        "设置默认" => "setdefault",
        "弹出项" => "popitem",
        // 字符串
        "分割" => "split",
        "连接" => "join",
        "替换" => "replace",
        "去除空白" => "strip",
        "左去除" => "lstrip",
        "右去除" => "rstrip",
        "大写" => "upper",
        "小写" => "lower",
        "首字母大写" => "capitalize",
        "查找" => "find",
        "开始于" => "startswith",
        "结束于" => "endswith",
        "格式化" => "format",
        "编码" => "encode",
        "解码" => "decode",
        // 集合
        "加入" => "add",
        "并集" => "union",
        "交集" => "intersection",
        "差集" => "difference",
        "对称差" => "symmetric_difference",
        "子集" => "issubset",
        "超集" => "issuperset",
        "丢弃" => "discard",
        // 魔法方法
        "魔法初始化" => "__init__",
        "魔法新建" => "__new__",
        "魔法销毁" => "__del__",
        "魔法字符串表示" => "__str__",
        "魔法表达式" => "__repr__",
        "魔法字节表示" => "__bytes__",
        "魔法格式化" => "__format__",
        "魔法等于" => "__eq__",
        "魔法不等于" => "__ne__",
        "魔法小于" => "__lt__",
        "魔法小于等于" => "__le__",
        "魔法大于" => "__gt__",
        "魔法大于等于" => "__ge__",
        "魔法哈希" => "__hash__",
        "魔法布尔" => "__bool__",
        "魔法属性获取" => "__getattr__",
        "魔法属性设置" => "__setattr__",
        "魔法属性删除" => "__delattr__",
        "魔法属性获取项" => "__getitem__",
        "魔法属性设置项" => "__setitem__",
        "魔法属性删除项" => "__delitem__",
        "魔法长度" => "__len__",
        "魔法可迭代" => "__iter__",
        "魔法迭代下一个" => "__next__",
        "魔法反转" => "__reversed__",
        "魔法包含" => "__contains__",
        "魔法加" => "__add__",
        "魔法减" => "__sub__",
        "魔法乘" => "__mul__",
        "魔法除" => "__truediv__",
        "魔法地板除" => "__floordiv__",
        "魔法取余" => "__mod__",
        "魔法取幂" => "__pow__",
        "魔法左移" => "__lshift__",
        "魔法右移" => "__rshift__",
        "魔法按位与" => "__and__",
        "魔法按位或" => "__or__",
        "魔法按位异或" => "__xor__",
        "魔法取反" => "__invert__",
        "魔法可调用" => "__call__",
        "魔法进入" => "__enter__",
        "魔法退出" => "__exit__",
        "魔法拷贝" => "__copy__",
        "魔法深拷贝" => "__deepcopy__",
        "魔法名称" => "__name__",
        "魔法索引" => "__index__",
        "魔法整数" => "__int__",
        "魔法小数" => "__float__",
        "魔法绝对值" => "__abs__",
        "魔法负" => "__neg__",
        "魔法正" => "__pos__",
        _ => method,
    }
}

fn render_pattern(pattern: &Pattern) -> String {
    match pattern {
        Pattern::Literal(expr) => ast_to_python(expr, 0),
        Pattern::Capture(name) => name.clone(),
        Pattern::Wildcard => "_".to_string(),
        Pattern::Value(name) => name.clone(),
        Pattern::Or(patterns) => patterns
            .iter()
            .map(render_pattern)
            .collect::<Vec<_>>()
            .join(" | "),
        Pattern::Sequence(patterns) => format!(
            "[{}]",
            patterns
                .iter()
                .map(render_pattern)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Pattern::Mapping(entries, rest) => {
            let mut parts = entries
                .iter()
                .map(|(key, value)| format!("{}: {}", ast_to_python(key, 0), render_pattern(value)))
                .collect::<Vec<_>>();
            if let Some(rest) = rest {
                parts.push(format!("**{}", rest));
            }
            format!("{{{}}}", parts.join(", "))
        }
        Pattern::Class {
            name,
            positional,
            keywords,
        } => {
            let mut parts = positional.iter().map(render_pattern).collect::<Vec<_>>();
            parts.extend(
                keywords
                    .iter()
                    .map(|(name, pattern)| format!("{}={}", name, render_pattern(pattern))),
            );
            format!("{}({})", name, parts.join(", "))
        }
        Pattern::As(pattern, name) => format!("{} as {}", render_pattern(pattern), name),
        Pattern::Star(name) => format!("*{}", name),
    }
}

fn quote_string(raw: &str) -> String {
    raw.replace(['“', '”'], "\"").replace(['‘', '’'], "'")
}

pub fn ast_to_python(node: &AstNode, indent: usize) -> String {
    let ind = indent_str(indent);
    match node {
        AstNode::Program(stmts) => stmts
            .iter()
            .map(|stmt| ast_to_python(stmt, indent))
            .collect::<Vec<_>>()
            .join("\n"),

        AstNode::Assign { target, value } => format!(
            "{}{} = {}",
            ind,
            ast_to_python(target, 0),
            ast_to_python(value, 0)
        ),
        AstNode::AugAssign { target, op, value } => format!(
            "{}{} {} {}",
            ind,
            ast_to_python(target, 0),
            op,
            ast_to_python(value, 0)
        ),
        AstNode::MultiAssign { targets, values } => format!(
            "{}{} = {}",
            ind,
            targets
                .iter()
                .map(|t| ast_to_python(t, 0))
                .collect::<Vec<_>>()
                .join(", "),
            values
                .iter()
                .map(|v| ast_to_python(v, 0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::AnnAssign {
            target,
            annotation,
            value,
        } => {
            let mut out = format!(
                "{}{}: {}",
                ind,
                ast_to_python(target, 0),
                ast_to_python(annotation, 0)
            );
            if let Some(value) = value {
                out.push_str(&format!(" = {}", ast_to_python(value, 0)));
            }
            out
        }
        AstNode::ExprStmt(expr) => format!("{}{}", ind, ast_to_python(expr, 0)),

        AstNode::Call { func, args } => format!(
            "{}({})",
            ast_to_python(func, 0),
            args.iter()
                .map(|arg| ast_to_python(arg, 0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::KeywordArg { name, value } => {
            format!("{}={}", name, ast_to_python(value, 0))
        }
        AstNode::StarredArg(expr) => format!("*{}", ast_to_python(expr, 0)),
        AstNode::DoubleStarredArg(expr) => format!("**{}", ast_to_python(expr, 0)),
        AstNode::Identifier(name) => name.clone(),
        AstNode::Integer(n) => {
            if n.starts_with('-') {
                format!("({})", n)
            } else {
                n.clone()
            }
        }
        AstNode::Float(f) => {
            if f.starts_with('-') {
                format!("({})", f)
            } else {
                f.clone()
            }
        }
        AstNode::Complex(c) => {
            if c.starts_with('-') {
                format!("({})", c)
            } else {
                c.clone()
            }
        }
        AstNode::Ellipsis => "...".to_string(),
        AstNode::String(s) => quote_string(s),
        AstNode::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        AstNode::None => "None".to_string(),
        AstNode::BinaryOp { left, op, right } => format!(
            "{} {} {}",
            ast_to_python(left, 0),
            op,
            ast_to_python(right, 0)
        ),
        AstNode::Compare {
            left,
            ops,
            comparators,
        } => {
            let mut out = ast_to_python(left, 0);
            for (op, comparator) in ops.iter().zip(comparators.iter()) {
                out.push_str(&format!(" {} {}", op, ast_to_python(comparator, 0)));
            }
            out
        }
        AstNode::UnaryOp { op, expr } => {
            if op == "not" {
                format!("(not {})", ast_to_python(expr, 0))
            } else {
                format!("({}{})", op, ast_to_python(expr, 0))
            }
        }
        AstNode::Conditional { cond, body, orelse } => format!(
            "({} if {} else {})",
            ast_to_python(body, 0),
            ast_to_python(cond, 0),
            ast_to_python(orelse, 0)
        ),
        AstNode::NamedExpr { target, value } => format!(
            "({} := {})",
            ast_to_python(target, 0),
            ast_to_python(value, 0)
        ),
        AstNode::Lambda { params, body } => {
            format!(
                "lambda {}: {}",
                render_params(params),
                ast_to_python(body, 0)
            )
        }
        AstNode::Paren(inner) => format!("({})", ast_to_python(inner, 0)),
        AstNode::Yield(value) => match value {
            Some(expr) => format!("{}yield {}", ind, ast_to_python(expr, 0)),
            _ => format!("{}yield", ind),
        },
        AstNode::YieldFrom(expr) => format!("{}yield from {}", ind, ast_to_python(expr, 0)),
        AstNode::Await(expr) => format!("await {}", ast_to_python(expr, 0)),

        AstNode::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(|item| ast_to_python(item, 0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::Set(items) => {
            if items.is_empty() {
                "set()".to_string()
            } else {
                format!(
                    "{{{}}}",
                    items
                        .iter()
                        .map(|item| ast_to_python(item, 0))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
        }
        AstNode::Dict(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|item| match item {
                    DictItem::Pair(key, value) =>
                        format!("{}: {}", ast_to_python(key, 0), ast_to_python(value, 0)),
                    DictItem::Unpack(value) => {
                        format!("**{}", ast_to_python(value, 0))
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::Tuple(items) => {
            let rendered = items
                .iter()
                .map(|item| ast_to_python(item, 0))
                .collect::<Vec<_>>()
                .join(", ");
            if items.len() == 1 {
                format!("({},)", rendered)
            } else {
                format!("({})", rendered)
            }
        }
        AstNode::ListComp { expr, generators } => {
            format!("[{} {}]", ast_to_python(expr, 0), render_comp(generators))
        }
        AstNode::SetComp { expr, generators } => {
            format!("{{{} {}}}", ast_to_python(expr, 0), render_comp(generators))
        }
        AstNode::DictComp {
            key,
            value,
            generators,
        } => format!(
            "{{{}: {} {}}}",
            ast_to_python(key, 0),
            ast_to_python(value, 0),
            render_comp(generators)
        ),
        AstNode::GeneratorComp { expr, generators } => {
            format!("({} {})", ast_to_python(expr, 0), render_comp(generators))
        }

        AstNode::Index { value, index } => {
            if let AstNode::Tuple(items) = &**index {
                format!(
                    "{}[{}]",
                    ast_to_python(value, 0),
                    items
                        .iter()
                        .map(|item| ast_to_python(item, 0))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            } else {
                format!("{}[{}]", ast_to_python(value, 0), ast_to_python(index, 0))
            }
        }
        AstNode::Slice {
            value,
            start,
            end,
            step,
        } => {
            let start_str = start
                .as_ref()
                .map(|node| ast_to_python(node, 0))
                .unwrap_or_default();
            let end_str = end
                .as_ref()
                .map(|node| ast_to_python(node, 0))
                .unwrap_or_default();
            if let Some(step) = step {
                format!(
                    "{}[{}:{}:{}]",
                    ast_to_python(value, 0),
                    start_str,
                    end_str,
                    ast_to_python(step, 0)
                )
            } else {
                format!("{}[{}:{}]", ast_to_python(value, 0), start_str, end_str)
            }
        }
        AstNode::Attribute { value, attr } => {
            format!("{}.{}", ast_to_python(value, 0), translate_method(attr))
        }

        AstNode::If { cond, body, orelse } => {
            let cond_str = match &**cond {
                AstNode::Paren(inner) => ast_to_python(inner, 0),
                _ => ast_to_python(cond, 0),
            };
            let mut result = format!("{}if {}:\n{}", ind, cond_str, render_body(body, indent + 1));
            let mut orelse_ref = orelse;
            while !orelse_ref.is_empty() {
                if orelse_ref.len() == 1 {
                    if let AstNode::If {
                        cond: elif_cond,
                        body: elif_body,
                        orelse: elif_orelse,
                    } = &orelse_ref[0]
                    {
                        let elif_cond_str = match &**elif_cond {
                            AstNode::Paren(inner) => ast_to_python(inner, 0),
                            _ => ast_to_python(elif_cond, 0),
                        };
                        result.push_str(&format!(
                            "\n{}elif {}:\n{}",
                            ind,
                            elif_cond_str,
                            render_body(elif_body, indent + 1)
                        ));
                        orelse_ref = elif_orelse;
                        continue;
                    }
                }
                result.push_str(&format!(
                    "\n{}else:\n{}",
                    ind,
                    render_body(orelse_ref, indent + 1)
                ));
                break;
            }
            result
        }
        AstNode::While { cond, body, orelse } => {
            let mut result = format!(
                "{}while {}:\n{}",
                ind,
                ast_to_python(cond, 0),
                render_body(body, indent + 1)
            );
            if !orelse.is_empty() {
                result.push_str(&format!(
                    "\n{}else:\n{}",
                    ind,
                    render_body(orelse, indent + 1)
                ));
            }
            result
        }
        AstNode::For {
            var,
            iter,
            body,
            orelse,
            is_async,
        } => {
            let mut result = format!(
                "{}{}for {} in {}:\n{}",
                ind,
                if *is_async { "async " } else { "" },
                var,
                ast_to_python(iter, 0),
                render_body(body, indent + 1)
            );
            if !orelse.is_empty() {
                result.push_str(&format!(
                    "\n{}else:\n{}",
                    ind,
                    render_body(orelse, indent + 1)
                ));
            }
            result
        }
        AstNode::Try {
            body,
            handlers,
            orelse,
            finalbody,
        } => {
            let mut result = format!("{}try:\n{}", ind, render_body(body, indent + 1));
            for handler in handlers {
                result.push_str(&format!("\n{}except", ind));
                if let Some(exc) = &handler.exc {
                    result.push(' ');
                    result.push_str(&ast_to_python(exc, 0));
                }
                if let Some(name) = &handler.name {
                    result.push_str(&format!(" as {}", name));
                }
                result.push_str(&format!(":\n{}", render_body(&handler.body, indent + 1)));
            }
            if !orelse.is_empty() {
                result.push_str(&format!(
                    "\n{}else:\n{}",
                    ind,
                    render_body(orelse, indent + 1)
                ));
            }
            if !finalbody.is_empty() {
                result.push_str(&format!(
                    "\n{}finally:\n{}",
                    ind,
                    render_body(finalbody, indent + 1)
                ));
            }
            result
        }
        AstNode::With {
            items,
            body,
            is_async,
        } => {
            let items_str = items
                .iter()
                .map(|(context, target)| {
                    let mut out = ast_to_python(context, 0);
                    if let Some(target) = target {
                        out.push_str(&format!(" as {}", target));
                    }
                    out
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{}{}with {}:\n{}",
                ind,
                if *is_async { "async " } else { "" },
                items_str,
                render_body(body, indent + 1)
            )
        }
        AstNode::Match { subject, cases } => {
            let mut result = format!("{}match {}:\n", ind, ast_to_python(subject, 0));
            for case in cases {
                result.push_str(&format!(
                    "{}    case {}",
                    ind,
                    render_pattern(&case.pattern)
                ));
                if let Some(guard) = &case.guard {
                    result.push_str(&format!(" if {}", ast_to_python(guard, 0)));
                }
                result.push_str(&format!(":\n{}", render_body(&case.body, indent + 2)));
                result.push('\n');
            }
            if result.ends_with('\n') {
                result.pop();
            }
            result
        }
        AstNode::Return(value) => match value {
            Some(expr) => format!("{}return {}", ind, ast_to_python(expr, 0)),
            None => format!("{}return", ind),
        },
        AstNode::Raise { exc, cause } => {
            let mut result = format!("{}raise", ind);
            if let Some(exc) = exc {
                result.push(' ');
                result.push_str(&ast_to_python(exc, 0));
            }
            if let Some(cause) = cause {
                result.push_str(&format!(" from {}", ast_to_python(cause, 0)));
            }
            result
        }
        AstNode::Assert { test, msg } => {
            let mut result = format!("{}assert {}", ind, ast_to_python(test, 0));
            if let Some(msg) = msg {
                result.push_str(&format!(", {}", ast_to_python(msg, 0)));
            }
            result
        }
        AstNode::Delete(targets) => format!(
            "{}del {}",
            ind,
            targets
                .iter()
                .map(|target| ast_to_python(target, 0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::Global(names) => format!("{}global {}", ind, names.join(", ")),
        AstNode::Nonlocal(names) => format!("{}nonlocal {}", ind, names.join(", ")),
        AstNode::Break => format!("{}break", ind),
        AstNode::Continue => format!("{}continue", ind),
        AstNode::Pass => format!("{}pass", ind),
        AstNode::Def {
            name,
            params,
            returns,
            body,
            is_async,
        } => {
            let returns_str = returns
                .as_ref()
                .map(|annotation| format!(" -> {}", ast_to_python(annotation, 0)))
                .unwrap_or_default();
            format!(
                "{}{}def {}({}){}:\n{}",
                ind,
                if *is_async { "async " } else { "" },
                name,
                render_params(params),
                returns_str,
                render_body(body, indent + 1)
            )
        }
        AstNode::DecoratedDef {
            decorators,
            name,
            params,
            returns,
            body,
            is_async,
        } => {
            let returns_str = returns
                .as_ref()
                .map(|annotation| format!(" -> {}", ast_to_python(annotation, 0)))
                .unwrap_or_default();
            let decorators_str = decorators
                .iter()
                .map(|d| format!("{}@{}", ind, ast_to_python(d, 0)))
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "{}\n{}{}def {}({}){}:\n{}",
                decorators_str,
                ind,
                if *is_async { "async " } else { "" },
                name,
                render_params(params),
                returns_str,
                render_body(body, indent + 1)
            )
        }
        AstNode::Class { name, bases, body } => {
            let bases_str = if bases.is_empty() {
                String::new()
            } else {
                format!(
                    "({})",
                    bases
                        .iter()
                        .map(|base| ast_to_python(base, 0))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            format!(
                "{}class {}{}:\n{}",
                ind,
                name,
                bases_str,
                render_body(body, indent + 1)
            )
        }
        AstNode::DecoratedClass {
            decorators,
            name,
            bases,
            body,
        } => {
            let decorators_str = decorators
                .iter()
                .map(|d| format!("{}@{}", ind, ast_to_python(d, 0)))
                .collect::<Vec<_>>()
                .join("\n");
            let bases_str = if bases.is_empty() {
                String::new()
            } else {
                format!(
                    "({})",
                    bases
                        .iter()
                        .map(|base| ast_to_python(base, 0))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            format!(
                "{}\n{}class {}{}:\n{}",
                decorators_str,
                ind,
                name,
                bases_str,
                render_body(body, indent + 1)
            )
        }

        AstNode::Import { modules } => format!(
            "{}import {}",
            ind,
            modules
                .iter()
                .map(|(module, alias)| match alias {
                    Some(alias) => format!("{} as {}", module, alias),
                    None => module.clone(),
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        AstNode::ImportFrom { module, names } => format!(
            "{}from {} import {}",
            ind,
            module,
            names
                .iter()
                .map(|(name, alias)| match alias {
                    Some(alias) => format!("{} as {}", name, alias),
                    None => name.clone(),
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}
