//! Adapted from Prism 1.30 grammars (see LICENSE-Prism).
//! Borrowed source slices, never HTML. Nested tokens mirror Prism's token.type
//! (aliases used by Prism.highlight are deliberately absent).

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grammar {
    Js,
    Ts,
    Jsx,
    Tsx,
    Json,
    Bash,
    Markup,
    Css,
}

impl Grammar {
    fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "js" | "javascript" => Self::Js,
            "ts" | "typescript" => Self::Ts,
            "jsx" => Self::Jsx,
            "tsx" => Self::Tsx,
            "json" | "webmanifest" => Self::Json,
            "sh" | "shell" | "bash" | "zsh" => Self::Bash,
            "markup" | "html" | "xml" | "svg" | "mathml" | "ssml" | "atom" | "rss" => Self::Markup,
            "css" => Self::Css,
            _ => return None,
        })
    }
}

struct Token<'a> {
    kind: &'static str,
    text: &'a str,
    children: Vec<Token<'a>>,
}
fn token<'a>(kind: &'static str, text: &'a str) -> Token<'a> {
    Token {
        kind,
        text,
        children: Vec::new(),
    }
}
fn group<'a>(kind: &'static str, text: &'a str, children: Vec<Token<'a>>) -> Token<'a> {
    Token {
        kind,
        text,
        children,
    }
}
fn draw(tokens: &[Token<'_>]) -> Element {
    rsx! {
        for t in tokens {
            if t.kind.is_empty() {
                {t.text}
            } else {
                span { class: "token {t.kind}",
                    if t.children.is_empty() { {t.text} } else { {draw(&t.children)} }
                }
            }
        }
    }
}

pub(super) fn render(source: &str, language: Option<&str>) -> Element {
    if let Some(grammar) = language.and_then(Grammar::parse)
        && source.encode_utf16().take(100_001).count() <= 100_000
    {
        draw(&scan(source, grammar, 0))
    } else {
        rsx! { "{source}" }
    }
}

fn prefix(s: &str, accept: impl Fn(char) -> bool) -> &str {
    &s[..s.find(|c| !accept(c)).unwrap_or(s.len())]
}
fn ident(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '$')
}
fn quoted(s: &str) -> Option<&str> {
    let mut chars = s.char_indices();
    let (_, quote) = chars.next()?;
    while let Some((i, c)) = chars.next() {
        if c == quote {
            return Some(&s[..i + c.len_utf8()]);
        }
        if c == '\\' {
            chars.next();
        }
    }
    None
}
fn balanced(s: &str, open: char, close: char) -> Option<&str> {
    let mut level = 0;
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if matches!(c, '"' | '\'' | '`') {
            rest = &rest[quoted(rest)?.len()..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        if c == open {
            level += 1;
        }
        if c == close {
            level -= 1;
            if level == 0 {
                return Some(&s[..s.len() - rest.len()]);
            }
        }
    }
    None
}
fn number(s: &str) -> &str {
    let mut rest = s.strip_prefix('-').unwrap_or(s);
    if ["0x", "0X", "0b", "0B", "0o", "0O"]
        .iter()
        .any(|p| rest.starts_with(*p))
    {
        rest = rest[2..].trim_start_matches(|c: char| c.is_ascii_hexdigit() || c == '_');
    } else {
        let digit = |c: char| c.is_ascii_digit() || c == '_';
        rest = rest.trim_start_matches(digit);
        if let Some(tail) = rest.strip_prefix('.') {
            rest = tail.trim_start_matches(digit);
        }
        if let Some(tail) = rest.strip_prefix(['e', 'E']) {
            let tail = tail.strip_prefix(['+', '-']).unwrap_or(tail);
            if tail.starts_with(digit) {
                rest = tail.trim_start_matches(digit);
            }
        }
    }
    rest = rest.strip_prefix('n').unwrap_or(rest);
    &s[..s.len() - rest.len()]
}

fn scan(source: &str, grammar: Grammar, depth: usize) -> Vec<Token<'_>> {
    use Grammar::*;
    if depth > 24 {
        return vec![token("", source)];
    }
    let mut out = Vec::new();
    let mut rest = source;
    let mut plain = 0;
    while let Some(c) = rest.chars().next() {
        let offset = source.len() - rest.len();
        let before = &source[..offset];
        let line = || prefix(rest, |x| !matches!(x, '\n' | '\r'));
        let t = if c.is_whitespace() {
            token("", prefix(rest, char::is_whitespace))
        } else if matches!(grammar, Jsx | Tsx | Markup) && rest.starts_with("<!--") {
            token(
                "comment",
                &rest[..rest.find("-->").map_or(rest.len(), |i| i + 3)],
            )
        } else if matches!(grammar, Jsx | Tsx | Markup)
            && c == '<'
            && (grammar != Tsx || !before.ends_with(ident) || rest.starts_with("</"))
            && let Some(tag) = tag(rest, grammar, depth)
        {
            tag
        } else if grammar == Markup {
            let limit = rest.floor_char_boundary(rest.len().min(32));
            if c == '&'
                && let Some(end) = rest[..limit].find(';')
            {
                token("entity", &rest[..=end])
            } else {
                token("", &rest[..c.len_utf8()])
            }
        } else if grammar == Bash {
            shell(rest, before, depth)
        } else if let Some(comment) = rest.strip_prefix("/*") {
            token(
                "comment",
                &rest[..comment.find("*/").map_or(rest.len(), |i| i + 4)],
            )
        } else if grammar != Css && rest.starts_with("//") && !before.ends_with(':') {
            token("comment", line())
        } else if matches!(c, '"' | '\'')
            && let Some(value) = quoted(rest)
        {
            let property = rest[value.len()..].trim_start().starts_with(':');
            token(
                match grammar {
                    Json if property => "property",
                    Js | Ts | Jsx | Tsx if property && before.trim_end().ends_with(['{', ',']) => {
                        "string-property"
                    }
                    _ => "string",
                },
                value,
            )
        } else if grammar == Css {
            css(rest, before)
        } else if c.is_ascii_digit()
            || ((c == '-' && grammar == Json || c == '.' && grammar != Json)
                && rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
        {
            token("number", number(rest))
        } else if grammar == Json {
            let word = prefix(rest, ident);
            match word {
                "true" | "false" => token("boolean", word),
                "null" => token("null", word),
                "" => token(
                    if "{}[],".contains(c) {
                        "punctuation"
                    } else if c == ':' {
                        "operator"
                    } else {
                        ""
                    },
                    &rest[..c.len_utf8()],
                ),
                _ => token("", word),
            }
        } else {
            script(rest, before, grammar, depth)
        };
        debug_assert!(!t.text.is_empty(), "each token must advance the scanner");
        rest = &rest[t.text.len()..];
        if !t.kind.is_empty() {
            if offset > plain {
                out.push(token("", &source[plain..offset]));
            }
            plain = offset + t.text.len();
            out.push(t);
        }
    }
    if plain < source.len() {
        out.push(token("", &source[plain..]));
    }
    out
}

fn script<'a>(s: &'a str, before: &str, grammar: Grammar, depth: usize) -> Token<'a> {
    let typed = matches!(grammar, Grammar::Ts | Grammar::Tsx);
    if s.starts_with('`')
        && let Some(value) = quoted(s)
    {
        return template(value, depth);
    }
    if typed && let Some(decorator) = s.strip_prefix('@') {
        let name = prefix(decorator, ident);
        if !name.is_empty() {
            return group(
                "decorator",
                &s[..1 + name.len()],
                vec![token("at", "@"), token("function", name)],
            );
        }
    }
    if s.starts_with('/')
        && let Some(regex) = regex_literal(s, before)
    {
        return regex;
    }
    if !typed && before.trim_end().ends_with('(') && !s.starts_with(')') && depth < 24 {
        let context = before.trim_end().trim_end_matches('(').trim_end();
        let function = context
            .trim_end_matches(ident)
            .trim_end()
            .ends_with("function")
            || context.ends_with("function");
        if let Some(end) = s.find(['(', ')', ';', '\n'])
            && end > 0
            && s[end..].starts_with(')')
            && (function || s[end + 1..].trim_start().starts_with("=>"))
        {
            let args = s[..end].trim_end();
            return group("parameter", args, scan(args, grammar, depth + 1));
        }
    }
    let word = prefix(s, ident);
    if !word.is_empty() {
        let after = s[word.len()..].trim_start();
        let prev = if before.ends_with(char::is_whitespace) {
            before
                .trim_end()
                .rsplit(|c| !ident(c))
                .next()
                .unwrap_or_default()
        } else {
            ""
        };
        if typed
            && after.starts_with('<')
            && let Some(types) = balanced(after, '<', '>')
            && after[types.len()..].trim_start().starts_with('(')
        {
            let mut inner = vec![token("function", word)];
            let space = &s[word.len()..s.len() - after.len()];
            if !space.is_empty() {
                inner.push(token("", space));
            }
            inner.push(group("generic", types, scan(types, grammar, depth + 1)));
            return group(
                "generic-function",
                &s[..s.len() - after.len() + types.len()],
                inner,
            );
        }
        let kind = if matches!(
            prev,
            "class" | "extends" | "implements" | "instanceof" | "interface" | "new"
        ) || (typed && prev == "type")
        {
            "class-name"
        } else if !before.ends_with('.')
            && matches!(
                word,
                "as" | "assert"
                    | "async"
                    | "await"
                    | "break"
                    | "case"
                    | "catch"
                    | "class"
                    | "const"
                    | "continue"
                    | "debugger"
                    | "default"
                    | "delete"
                    | "do"
                    | "else"
                    | "enum"
                    | "export"
                    | "extends"
                    | "finally"
                    | "for"
                    | "from"
                    | "function"
                    | "if"
                    | "implements"
                    | "import"
                    | "in"
                    | "instanceof"
                    | "interface"
                    | "let"
                    | "new"
                    | "null"
                    | "of"
                    | "package"
                    | "private"
                    | "protected"
                    | "public"
                    | "return"
                    | "static"
                    | "super"
                    | "switch"
                    | "this"
                    | "throw"
                    | "try"
                    | "typeof"
                    | "undefined"
                    | "var"
                    | "void"
                    | "while"
                    | "with"
                    | "yield"
            )
            || typed
                && matches!(
                    word,
                    "abstract"
                        | "declare"
                        | "is"
                        | "keyof"
                        | "readonly"
                        | "require"
                        | "asserts"
                        | "infer"
                        | "module"
                        | "namespace"
                        | "type"
                )
        {
            "keyword"
        } else if matches!(word, "true" | "false") {
            "boolean"
        } else if matches!(word, "Infinity" | "NaN") {
            "number"
        } else if let Some(rhs) = after.strip_prefix(['=', ':'])
            && arrow(rhs.trim_start())
        {
            "function-variable"
        } else if !before.ends_with('.')
            && matches!(word, "get" | "set")
            && s[word.len()..].starts_with(char::is_whitespace)
            && after
                .starts_with(|c: char| ident(c) || matches!(c, '#' | '[' | '\'' | '"' | '0'..='9'))
        {
            "keyword"
        } else if !typed && after.starts_with("=>") {
            "parameter"
        } else if after.starts_with('(') {
            "function"
        } else if !typed && after.starts_with(':') && before.trim_end().ends_with(['{', ',']) {
            "literal-property"
        } else if word.starts_with(|c: char| c.is_ascii_uppercase())
            && word
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            "constant"
        } else if typed
            && matches!(
                word,
                "Array"
                    | "Function"
                    | "Promise"
                    | "any"
                    | "boolean"
                    | "console"
                    | "never"
                    | "number"
                    | "string"
                    | "symbol"
                    | "unknown"
            )
        {
            "builtin"
        } else {
            ""
        };
        return token(kind, word);
    }
    if let Some(op) = [
        "===", "!==", ">>>=", "...", "**=", "&&=", "||=", "??=", "<<=", ">>=", ">>>", "++", "--",
        "**", "=>", "&&", "||", "==", "!=", "<<", ">>", "-=", "+=", "*=", "/=", "%=", "&=", "|=",
        "^=", "<=", ">=", "??", "?.",
    ]
    .into_iter()
    .find(|p| s.starts_with(p))
    {
        return token("operator", op);
    }
    let c = s.chars().next().unwrap_or_default();
    token(
        if "{}[];(),.".contains(c) {
            "punctuation"
        } else if "-+*/%&|^!=<>?~:".contains(c) {
            "operator"
        } else {
            ""
        },
        &s[..c.len_utf8()],
    )
}
fn regex_literal<'a>(s: &'a str, before: &str) -> Option<Token<'a>> {
    let context = before.trim_end();
    if !context.is_empty()
        && !context.ends_with("return")
        && !context.ends_with("yield")
        && context.ends_with(|c| ident(c) || ".\"')]}".contains(c))
    {
        return None;
    }
    let mut class = false;
    let mut chars = s.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' => class = true,
            ']' => class = false,
            '\n' | '\r' => break,
            '/' if !class && i > 1 => {
                let flags = prefix(&s[i + 1..], |ch| "dgimsuvy".contains(ch));
                let mut parts = vec![
                    token("regex-delimiter", "/"),
                    token("regex-source", &s[1..i]),
                    token("regex-delimiter", "/"),
                ];
                if !flags.is_empty() {
                    parts.push(token("regex-flags", flags));
                }
                return Some(group("regex", &s[..i + 1 + flags.len()], parts));
            }
            _ => {}
        }
    }
    None
}

fn arrow(rhs: &str) -> bool {
    let rhs = rhs.strip_prefix("async ").unwrap_or(rhs).trim_start();
    if rhs.starts_with("function") {
        return true;
    }
    let args = if rhs.starts_with('(') {
        balanced(rhs, '(', ')').unwrap_or_default()
    } else {
        prefix(rhs, ident)
    };
    !args.is_empty() && rhs[args.len()..].trim_start().starts_with("=>")
}
fn template(s: &str, depth: usize) -> Token<'_> {
    let mut children = vec![token("template-punctuation", "`")];
    let mut body = &s[1..s.len() - 1];
    while let Some(i) = body.find("${")
        && let Some(part) = balanced(&body[i + 1..], '{', '}')
    {
        if i > 0 {
            children.push(token("string", &body[..i]));
        }
        let mut inner = vec![token("interpolation-punctuation", "${")];
        inner.extend(scan(&part[1..part.len() - 1], Grammar::Js, depth + 1));
        inner.push(token("interpolation-punctuation", "}"));
        children.push(group("interpolation", &body[i..i + 1 + part.len()], inner));
        body = &body[i + 1 + part.len()..];
    }
    if !body.is_empty() {
        children.push(token("string", body));
    }
    children.push(token("template-punctuation", "`"));
    group("template-string", s, children)
}

fn tag(s: &str, grammar: Grammar, depth: usize) -> Option<Token<'_>> {
    let start = if s.starts_with("</") { "</" } else { "<" };
    let jsx = grammar != Grammar::Markup;
    let name = prefix(&s[start.len()..], |c| ident(c) || ".:-".contains(c));
    let mut rest = &s[start.len() + name.len()..];
    if name.is_empty() && !(jsx && rest.starts_with('>')) {
        return None;
    }
    let mut head = vec![token("punctuation", start)];
    if !name.is_empty() {
        head.push(token(
            if jsx && name.starts_with(|c: char| c.is_ascii_uppercase()) {
                "class-name"
            } else {
                ""
            },
            name,
        ));
    }
    let mut children = vec![group("tag", &s[..s.len() - rest.len()], head)];
    loop {
        let space = prefix(rest, char::is_whitespace);
        if !space.is_empty() {
            children.push(token("", space));
            rest = &rest[space.len()..];
        }
        if rest.starts_with("/>") || rest.starts_with('>') {
            let n = if rest.starts_with('/') { 2 } else { 1 };
            children.push(token("punctuation", &rest[..n]));
            return Some(group("tag", &s[..s.len() - rest.len() + n], children));
        }
        if jsx && rest.starts_with("{...") {
            let spread = balanced(rest, '{', '}')?;
            children.push(group("spread", spread, scan(spread, grammar, depth + 1)));
            rest = &rest[spread.len()..];
            continue;
        }
        let attr = prefix(rest, |c| ident(c) || ".:-".contains(c));
        if attr.is_empty() {
            return None;
        }
        children.push(token("attr-name", attr));
        rest = &rest[attr.len()..];
        if let Some(value) = rest.strip_prefix('=') {
            if jsx && value.starts_with('{') {
                let expr = balanced(value, '{', '}')?;
                let mut inner = vec![token("script-punctuation", "=")];
                inner.extend(scan(expr, grammar, depth + 1));
                children.push(group("script", &rest[..1 + expr.len()], inner));
                rest = &value[expr.len()..];
            } else {
                let mut inner = vec![token("punctuation", "=")];
                let value = if value.starts_with(['"', '\'']) {
                    let q = quoted(value)?;
                    inner.push(token("punctuation", &q[..1]));
                    if q.len() > 2 {
                        inner.push(token("", &q[1..q.len() - 1]));
                    }
                    inner.push(token("punctuation", &q[q.len() - 1..]));
                    q
                } else {
                    let raw = prefix(value, |c| !c.is_whitespace() && !"/>".contains(c));
                    if raw.is_empty() {
                        return None;
                    }
                    inner.push(token("", raw));
                    raw
                };
                children.push(group("attr-value", &rest[..1 + value.len()], inner));
                rest = &rest[1 + value.len()..];
            }
        }
    }
}

fn variable(s: &str) -> Option<Token<'_>> {
    let tail = s.strip_prefix('$')?;
    if tail.starts_with('{') {
        let end = tail.find('}')?;
        let name = &tail[1..end];
        let inner = if environment(name) {
            vec![token("", "${"), token("environment", name), token("", "}")]
        } else {
            vec![]
        };
        return Some(group("variable", &s[..end + 2], inner));
    }
    let name = prefix(tail, |c| c.is_ascii_alphanumeric() || c == '_');
    if name.is_empty() {
        return tail
            .starts_with(['#', '?', '*', '!', '@', '$'])
            .then(|| token("variable", &s[..2]));
    }
    Some(token(
        if environment(name) {
            "environment"
        } else {
            "variable"
        },
        &s[..1 + name.len()],
    ))
}

fn shell<'a>(s: &'a str, before: &str, depth: usize) -> Token<'a> {
    let c = s.chars().next().unwrap_or_default();
    if c == '#' {
        return token(
            if before.is_empty() && s.starts_with("#!") {
                "shebang"
            } else {
                "comment"
            },
            prefix(s, |x| !matches!(x, '\n' | '\r')),
        );
    }
    if c == '$' {
        if s.starts_with("$(")
            && let Some(expr) = balanced(&s[1..], '(', ')')
        {
            let mut parts = vec![token("variable", "$(")];
            parts.extend(scan(&expr[1..expr.len() - 1], Grammar::Bash, depth + 1));
            parts.push(token("variable", ")"));
            return group("variable", &s[..expr.len() + 1], parts);
        }
        if let Some(var) = variable(s) {
            return var;
        }
    }
    if matches!(c, '"' | '\'')
        && let Some(q) = quoted(s)
    {
        if c == '\'' {
            return token("string", q);
        }
        let mut parts = Vec::new();
        let mut start = 0;
        for (i, ch) in q.char_indices() {
            if i < start {
                continue;
            }
            let part = if ch == '$' {
                variable(&q[i..])
            } else if ch == '\\'
                && q[i + 1..].starts_with(['a', 'b', 'c', 'e', 'f', 'n', 'r', 't', 'v', '\\', '"'])
            {
                Some(token("entity", &q[i..i + 2]))
            } else {
                None
            };
            if let Some(part) = part {
                if i > start {
                    parts.push(token("", &q[start..i]));
                }
                start = i + part.text.len();
                parts.push(part);
            }
        }
        if start < q.len() {
            parts.push(token("", &q[start..]));
        }
        return group("string", q, parts);
    }
    let boundary =
        before.is_empty() || before.ends_with(|x: char| x.is_whitespace() || ";|&".contains(x));
    let word = prefix(s, |x| x.is_alphanumeric() || "_-.".contains(x));
    if !word.is_empty() {
        let after = &s[word.len()..];
        let kind = if boundary && word.starts_with('-') && word.len() > 1 {
            "parameter"
        } else if boundary && (after.starts_with('=') || after.starts_with("+=")) {
            "assign-left"
        } else if environment(word) {
            "environment"
        } else if !boundary
            || !(after.is_empty()
                || after.starts_with(|x: char| x.is_whitespace() || ");|&".contains(x)))
        {
            ""
        } else if command(word) {
            "function"
        } else if matches!(
            word,
            "case"
                | "do"
                | "done"
                | "elif"
                | "else"
                | "esac"
                | "fi"
                | "for"
                | "function"
                | "if"
                | "in"
                | "select"
                | "then"
                | "until"
                | "while"
        ) {
            "keyword"
        } else if matches!(
            word,
            "." | "alias"
                | "bind"
                | "break"
                | "builtin"
                | "caller"
                | "cd"
                | "command"
                | "continue"
                | "declare"
                | "echo"
                | "enable"
                | "eval"
                | "exec"
                | "exit"
                | "export"
                | "getopts"
                | "hash"
                | "help"
                | "let"
                | "local"
                | "logout"
                | "mapfile"
                | "printf"
                | "pwd"
                | "read"
                | "readarray"
                | "readonly"
                | "return"
                | "set"
                | "shift"
                | "shopt"
                | "source"
                | "test"
                | "times"
                | "trap"
                | "type"
                | "typeset"
                | "ulimit"
                | "umask"
                | "unalias"
                | "unset"
        ) {
            "builtin"
        } else if matches!(word, "true" | "false") {
            "boolean"
        } else if word.starts_with(|x: char| x.is_ascii_digit()) && word.parse::<f64>().is_ok() {
            "number"
        } else {
            ""
        };
        return token(kind, word);
    }
    if let Some(op) = [
        "<<<", "<<-", ">>", "<<", "||", "&&", "|&", "<>", ">|", "+=", "==", "=~", "!=", ">&", "<&",
        ">=", "<=", "&>",
    ]
    .into_iter()
    .find(|p| s.starts_with(p))
    {
        return token("operator", op);
    }
    token(
        if "=!<>&|".contains(c) {
            "operator"
        } else if "(){}[];\\".contains(c) {
            "punctuation"
        } else {
            ""
        },
        &s[..c.len_utf8()],
    )
}
fn css<'a>(s: &'a str, before: &str) -> Token<'a> {
    if (before.trim_end().is_empty() || before.trim_end().ends_with(['{', '}']))
        && let Some(i) = s.find([';', '{', '}'])
        && i > 0
        && s[i..].starts_with('{')
    {
        return token("selector", s[..i].trim_end());
    }
    if s.starts_with("!important") {
        return token("important", "!important");
    }
    let word = prefix(s, |c| ident(c) || c == '-');
    if !word.is_empty() {
        let next = &s[word.len()..];
        return token(
            if next.trim_start().starts_with(':') {
                "property"
            } else if next.starts_with('(') {
                "function"
            } else {
                ""
            },
            word,
        );
    }
    let c = s.chars().next().unwrap_or_default();
    token(
        if "{}():;,".contains(c) {
            "punctuation"
        } else {
            ""
        },
        &s[..c.len_utf8()],
    )
}

// Prism 1.30 bash vocabulary.
fn command(word: &str) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "add", "apropos", "apt", "apt-cache", "apt-get", "aptitude", "aspell", "automysqlbackup",
        "awk", "basename", "bash", "bc", "bconsole", "bg", "bzip2", "cal", "cargo", "cat",
        "cfdisk", "chgrp", "chkconfig", "chmod", "chown", "chroot", "cksum", "clear", "cmp",
        "column", "comm", "composer", "cp", "cron", "crontab", "csplit", "curl", "cut", "date",
        "dc", "dd", "ddrescue", "debootstrap", "df", "diff", "diff3", "dig", "dir", "dircolors",
        "dirname", "dirs", "dmesg", "docker", "docker-compose", "du", "egrep", "eject", "env",
        "ethtool", "expand", "expect", "expr", "fdformat", "fdisk", "fg", "fgrep", "file", "find",
        "fmt", "fold", "format", "free", "fsck", "ftp", "fuser", "gawk", "git", "gparted", "grep",
        "groupadd", "groupdel", "groupmod", "groups", "grub-mkconfig", "gzip", "halt", "head",
        "hg", "history", "host", "hostname", "htop", "iconv", "id", "ifconfig", "ifdown", "ifup",
        "import", "install", "ip", "java", "jobs", "join", "kill", "killall", "less", "link", "ln",
        "locate", "logname", "logrotate", "look", "lpc", "lpr", "lprint", "lprintd", "lprintq",
        "lprm", "ls", "lsof", "lynx", "make", "man", "mc", "mdadm", "mkconfig", "mkdir", "mke2fs",
        "mkfifo", "mkfs", "mkisofs", "mknod", "mkswap", "mmv", "more", "most", "mount", "mtools",
        "mtr", "mutt", "mv", "nano", "nc", "netstat", "nice", "nl", "node", "nohup", "notify-send",
        "npm", "nslookup", "op", "open", "parted", "passwd", "paste", "pathchk", "ping", "pkill",
        "pnpm", "podman", "podman-compose", "popd", "pr", "printcap", "printenv", "ps", "pushd",
        "pv", "quota", "quotacheck", "quotactl", "ram", "rar", "rcp", "reboot", "remsync",
        "rename", "renice", "rev", "rm", "rmdir", "rpm", "rsync", "scp", "screen", "sdiff", "sed",
        "sendmail", "seq", "service", "sftp", "sh", "shellcheck", "shuf", "shutdown", "sleep",
        "slocate", "sort", "split", "ssh", "stat", "strace", "su", "sudo", "sum", "suspend",
        "swapon", "sync", "sysctl", "tac", "tail", "tar", "tee", "time", "timeout", "top", "touch",
        "tr", "traceroute", "tsort", "tty", "umount", "uname", "unexpand", "uniq", "units",
        "unrar", "unshar", "unzip", "update-grub", "uptime", "useradd", "userdel", "usermod",
        "users", "uudecode", "uuencode", "v", "vcpkg", "vdir", "vi", "vim", "virsh", "vmstat",
        "wait", "watch", "wc", "wget", "whereis", "which", "who", "whoami", "write", "xargs",
        "xdg-open", "yarn", "yes", "zenity", "zip", "zsh", "zypper",
    ];
    WORDS.binary_search(&word).is_ok()
}

// Prism 1.30 bash vocabulary.
fn environment(word: &str) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "BASH", "BASHOPTS", "BASH_ALIASES", "BASH_ARGC", "BASH_ARGV", "BASH_CMDS",
        "BASH_COMPLETION_COMPAT_DIR", "BASH_LINENO", "BASH_REMATCH", "BASH_SOURCE",
        "BASH_VERSINFO", "BASH_VERSION", "COLORTERM", "COLUMNS", "COMP_WORDBREAKS",
        "DBUS_SESSION_BUS_ADDRESS", "DEFAULTS_PATH", "DESKTOP_SESSION", "DIRSTACK", "DISPLAY",
        "EUID", "GDMSESSION", "GDM_LANG", "GNOME_KEYRING_CONTROL", "GNOME_KEYRING_PID",
        "GPG_AGENT_INFO", "GROUPS", "HISTCONTROL", "HISTFILE", "HISTFILESIZE", "HISTSIZE", "HOME",
        "HOSTNAME", "HOSTTYPE", "IFS", "INSTANCE", "JOB", "LANG", "LANGUAGE", "LC_ADDRESS",
        "LC_ALL", "LC_IDENTIFICATION", "LC_MEASUREMENT", "LC_MONETARY", "LC_NAME", "LC_NUMERIC",
        "LC_PAPER", "LC_TELEPHONE", "LC_TIME", "LESSCLOSE", "LESSOPEN", "LINES", "LOGNAME",
        "LS_COLORS", "MACHTYPE", "MAILCHECK", "MANDATORY_PATH", "NO_AT_BRIDGE", "OLDPWD", "OPTERR",
        "OPTIND", "ORBIT_SOCKETDIR", "OSTYPE", "PAPERSIZE", "PATH", "PIPESTATUS", "PPID", "PS1",
        "PS2", "PS3", "PS4", "PWD", "RANDOM", "REPLY", "SECONDS", "SELINUX_INIT", "SESSION",
        "SESSIONTYPE", "SESSION_MANAGER", "SHELL", "SHELLOPTS", "SHLVL", "SSH_AUTH_SOCK", "TERM",
        "UID", "UPSTART_EVENTS", "UPSTART_INSTANCE", "UPSTART_JOB", "UPSTART_SESSION", "USER",
        "WINDOWID", "XAUTHORITY", "XDG_CONFIG_DIRS", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS",
        "XDG_GREETER_DATA_DIR", "XDG_MENU_PREFIX", "XDG_RUNTIME_DIR", "XDG_SEAT", "XDG_SEAT_PATH",
        "XDG_SESSION_DESKTOP", "XDG_SESSION_ID", "XDG_SESSION_PATH", "XDG_SESSION_TYPE",
        "XDG_VTNR", "XMODIFIERS",
    ];
    WORDS.binary_search(&word).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(tokens: &[Token<'_>], source: &str) {
        assert_eq!(tokens.iter().map(|t| t.text).collect::<String>(), source);
        for t in tokens {
            if !t.children.is_empty() {
                check(&t.children, t.text);
            }
        }
    }

    #[test]
    fn nested_tokens_reconstruct_the_source() {
        for (language, source) in [
            ("TS", "const msg: string = `hello ${name}!`;"),
            ("js", "function greet() { return '🌿'; }"),
            ("tsx", "return <Button onClick={onSave}>Save note</Button>;"),
            ("jsx", "<Box {...props} title=\"Example\" />"),
            ("json", r#"{"ok":true,"items":[null,-2.5e+3]}"#),
            ("shell", "echo \"$HOME/${dir}\" && git status # café"),
            ("html", "<span title=\"Hi\">&amp;</span>"),
            ("css", ".card { color: var(--ink); }"),
        ] {
            let tokens = scan(
                source,
                Grammar::parse(language).unwrap_or_else(|| panic!("{language}")),
                0,
            );
            check(&tokens, source);
            assert!(tokens.iter().any(|t| !t.kind.is_empty()));
        }
    }

    #[test]
    fn prism_token_types_do_not_include_aliases() {
        for (grammar, source, expected) in [
            (
                Grammar::Ts,
                "const n: number = 42;",
                &[
                    "keyword",
                    "operator",
                    "builtin",
                    "operator",
                    "number",
                    "punctuation",
                ][..],
            ),
            (
                Grammar::Json,
                r#"{"ok":true}"#,
                &[
                    "punctuation",
                    "property",
                    "operator",
                    "boolean",
                    "punctuation",
                ],
            ),
            (
                Grammar::Bash,
                "echo $HOME && git status",
                &["builtin", "environment", "operator", "function"],
            ),
            (Grammar::Jsx, "<Button onClick={save}/>", &["tag"]),
            (
                Grammar::Ts,
                "const get = (value: string) => value;",
                &[
                    "keyword",
                    "function-variable",
                    "operator",
                    "punctuation",
                    "operator",
                    "builtin",
                    "punctuation",
                    "operator",
                    "punctuation",
                ],
            ),
            (
                Grammar::Ts,
                "const set = new Set([1, 2]);",
                &[
                    "keyword",
                    "operator",
                    "keyword",
                    "class-name",
                    "punctuation",
                    "punctuation",
                    "number",
                    "punctuation",
                    "number",
                    "punctuation",
                    "punctuation",
                    "punctuation",
                ],
            ),
            (
                Grammar::Ts,
                "class A { get x() { return 1; } set x(v: number) {} }",
                &[
                    "keyword",
                    "class-name",
                    "punctuation",
                    "keyword",
                    "function",
                    "punctuation",
                    "punctuation",
                    "punctuation",
                    "keyword",
                    "number",
                    "punctuation",
                    "punctuation",
                    "keyword",
                    "function",
                    "punctuation",
                    "operator",
                    "builtin",
                    "punctuation",
                    "punctuation",
                    "punctuation",
                    "punctuation",
                ],
            ),
        ] {
            let tokens = scan(source, grammar, 0);
            assert_eq!(
                tokens
                    .iter()
                    .map(|t| t.kind)
                    .filter(|k| !k.is_empty())
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn preserves_tsx_grammar_inside_jsx_attribute_expressions() {
        fn has_literal_property(tokens: &[Token<'_>], text: &str) -> bool {
            tokens.iter().any(|t| {
                (t.kind == "literal-property" && t.text == text)
                    || has_literal_property(&t.children, text)
            })
        }

        let source = r#"<ShapeArtwork style={{ width: "100%", maxWidth: 400 }} />"#;
        let tsx = scan(source, Grammar::Tsx, 0);
        assert!(!has_literal_property(&tsx, "width"));
        assert!(!has_literal_property(&tsx, "maxWidth"));

        let jsx = scan(source, Grammar::Jsx, 0);
        assert!(has_literal_property(&jsx, "width"));
        assert!(has_literal_property(&jsx, "maxWidth"));
    }

    #[test]
    fn markup_entity_scan_handles_multibyte_utf8_across_32_byte_boundary() {
        // Place a multi-byte UTF-8 character straddling byte 32 after `&` without a `;`.
        let source = format!("&{}—end &amp; ok", "a".repeat(30));
        let tokens = scan(&source, Grammar::Markup, 0);
        assert!(
            tokens
                .iter()
                .any(|t| t.kind == "entity" && t.text == "&amp;")
        );
    }
}
