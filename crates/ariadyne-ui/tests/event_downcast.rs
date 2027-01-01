//! Static AST guard rejecting `.downcast::<web_sys::Event>()` on typed Dioxus events.
//!
//! In Dioxus 0.7.10 (`dioxus-web/src/events/mod.rs`), `Event::data().downcast::<T>()`
//! requires the exact concrete `web_sys` subtype. Only `CancelEvent`, `ClipboardEvent`,
//! `FormEvent`, `ImageEvent`, `MediaEvent`, `ScrollEvent`, `SelectionEvent`, and
//! `ToggleEvent` wrap `web_sys::Event` directly. Calling `downcast::<web_sys::Event>()`
//! on `AnimationEvent`, `CompositionEvent`, `DragEvent`, `FocusEvent`, `KeyboardEvent`,
//! `MountedEvent`, `MouseEvent`, `PointerEvent`, `ResizeEvent`, `TouchEvent`,
//! `TransitionEvent`, `VisibleEvent`, or `WheelEvent` (or their `Event<*Data>` forms)
//! always returns `None`.
//!
//! This guard scans every `.rs` file under `crates/ariadyne-ui/src/`, including
//! closures nested inside macro token streams such as `rsx!` and `attributes!`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use syn::parse::discouraged::Speculative;
use syn::parse::{ParseStream, Parser};
use syn::visit::{self, Visit};
use syn::{
    BinOp, Block, Expr, ExprClosure, ExprIf, ExprMethodCall, ExprWhile, FnArg, GenericArgument,
    Ident, ImplItemFn, Item, ItemFn, ItemUse, Local, Macro, Pat, PatType, PathArguments, Stmt,
    Token, TraitItemFn, Type, UseTree, braced, bracketed, parenthesized,
};

/// Dioxus event alias types whose `dioxus-web` backing data is a concrete `web_sys`
/// subclass rather than `web_sys::Event` (`dioxus-web-0.7.10/src/events/mod.rs`).
fn is_typed_web_event(name: &str) -> bool {
    matches!(
        name,
        "AnimationEvent"
            | "CompositionEvent"
            | "DragEvent"
            | "FocusEvent"
            | "KeyboardEvent"
            | "MountedEvent"
            | "MouseEvent"
            | "PointerEvent"
            | "ResizeEvent"
            | "TouchEvent"
            | "TransitionEvent"
            | "VisibleEvent"
            | "WheelEvent"
    )
}

/// Dioxus event payload types used in `Event<*Data>` whose `dioxus-web` backing data
/// is a concrete `web_sys` subclass rather than `web_sys::Event`.
fn is_typed_event_data(name: &str) -> bool {
    matches!(
        name,
        "AnimationData"
            | "CompositionData"
            | "DragData"
            | "FocusData"
            | "KeyboardData"
            | "MountedData"
            | "MouseData"
            | "PointerData"
            | "ResizeData"
            | "TouchData"
            | "TransitionData"
            | "VisibleData"
            | "WheelData"
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BindingKind {
    TypedEvent(String),
    DataAlias(String),
    Shadowed,
}

#[derive(Debug, PartialEq, Eq)]
struct Violation {
    binding: String,
    event_type: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StopAt {
    None,
    CommaOrSemicolon,
    Semicolon,
}

#[derive(Default)]
struct DowncastVisitor {
    /// Stack of lexical scopes; each scope maps local bindings to their tracked event kind.
    scopes: Vec<Vec<(String, BindingKind)>>,
    /// Stack of lexical scopes mapping imported leaf names to whether they resolve to `web_sys::Event`.
    event_imports: Vec<HashMap<String, bool>>,
    violations: Vec<Violation>,
}

impl DowncastVisitor {
    fn lookup_binding(&self, ident: &str) -> Option<&BindingKind> {
        for scope in self.scopes.iter().rev() {
            for (name, kind) in scope.iter().rev() {
                if name == ident {
                    return Some(kind);
                }
            }
        }
        None
    }

    fn lookup_typed_event(&self, ident: &str) -> Option<&str> {
        match self.lookup_binding(ident)? {
            BindingKind::TypedEvent(ty) => Some(ty.as_str()),
            BindingKind::DataAlias(_) | BindingKind::Shadowed => None,
        }
    }

    fn lookup_data_alias(&self, ident: &str) -> Option<&str> {
        match self.lookup_binding(ident)? {
            BindingKind::DataAlias(ty) => Some(ty.as_str()),
            BindingKind::TypedEvent(_) | BindingKind::Shadowed => None,
        }
    }

    fn bind(&mut self, name: String, kind: BindingKind) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.push((name, kind));
        } else {
            self.scopes.push(vec![(name, kind)]);
        }
    }

    fn is_imported_web_sys_event(&self, ident: &str) -> bool {
        for scope in self.event_imports.iter().rev() {
            if let Some(&is_event) = scope.get(ident) {
                return is_event;
            }
        }
        false
    }

    fn record_use_tree(&mut self, tree: &UseTree) {
        let mut found = HashMap::new();
        collect_use_event_aliases(tree, &[], &mut found);
        if !found.is_empty() {
            if let Some(scope) = self.event_imports.last_mut() {
                scope.extend(found);
            } else {
                self.event_imports.push(found);
            }
        }
    }

    fn with_scope<F>(&mut self, bindings: Vec<(String, BindingKind)>, f: F)
    where
        F: FnOnce(&mut Self),
    {
        self.scopes.push(bindings);
        self.event_imports.push(HashMap::new());
        f(self);
        self.event_imports.pop();
        self.scopes.pop();
    }

    fn is_web_sys_event_path(&self, path: &syn::Path) -> bool {
        let Some(last) = path.segments.last() else {
            return false;
        };
        if !matches!(last.arguments, PathArguments::None) {
            return false;
        }
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.len() >= 2 && segs[segs.len() - 2..] == ["web_sys", "Event"] {
            return true;
        }
        segs.len() == 1 && self.is_imported_web_sys_event(&segs[0])
    }

    fn is_web_sys_event_turbofish(&self, call: &ExprMethodCall) -> bool {
        let Some(turbofish) = &call.turbofish else {
            return false;
        };
        turbofish.args.len() == 1
            && matches!(
                turbofish.args.first(),
                Some(GenericArgument::Type(Type::Path(tp))) if self.is_web_sys_event_path(&tp.path)
            )
    }

    fn check_method_call(&mut self, call: &ExprMethodCall) {
        if call.method != "downcast" || !self.is_web_sys_event_turbofish(call) {
            return;
        }
        if let Some(receiver_ident) = event_data_receiver(&call.receiver) {
            if let Some(event_type) = self.lookup_typed_event(&receiver_ident) {
                self.violations.push(Violation {
                    binding: receiver_ident,
                    event_type: event_type.to_owned(),
                });
            }
            return;
        }
        if let Some(alias_ident) = bare_ident_receiver(&call.receiver)
            && let Some(event_type) = self.lookup_data_alias(&alias_ident)
        {
            self.violations.push(Violation {
                binding: alias_ident,
                event_type: event_type.to_owned(),
            });
        }
    }

    fn scan_macro(&mut self, mac: &Macro) {
        let tokens = mac.tokens.to_string();
        let parser = |input: ParseStream<'_>| {
            self.with_scope(Vec::new(), |visitor| {
                visitor.pre_scan_macro_uses(input);
                visitor.scan_token_stream(input, StopAt::None);
            });
            Ok(())
        };
        let _ = parser.parse_str(&tokens);
    }

    fn pre_scan_macro_uses(&mut self, input: ParseStream<'_>) {
        let fork = input.fork();
        while !fork.is_empty() {
            if fork.peek(Token![use]) {
                let use_fork = fork.fork();
                if let Ok(iu) = use_fork.parse::<ItemUse>() {
                    self.record_use_tree(&iu.tree);
                    fork.advance_to(&use_fork);
                    continue;
                }
            }
            let _ = fork.step(|cursor| match cursor.token_tree() {
                Some((_, next)) => Ok(((), next)),
                None => Err(cursor.error("eof")),
            });
        }
    }

    fn scan_token_stream(&mut self, input: ParseStream<'_>, stop_at: StopAt) {
        while !input.is_empty() {
            match stop_at {
                StopAt::CommaOrSemicolon if input.peek(Token![,]) || input.peek(Token![;]) => break,
                StopAt::Semicolon if input.peek(Token![;]) => break,
                _ => {}
            }
            if input.peek(syn::token::Brace) {
                if let Ok(content) = braced_content(input) {
                    self.with_scope(Vec::new(), |visitor| {
                        visitor.pre_scan_macro_uses(&content);
                        visitor.scan_token_stream(&content, StopAt::None);
                    });
                }
                continue;
            }
            if input.peek(syn::token::Paren) {
                if let Ok(content) = paren_content(input) {
                    self.scan_token_stream(&content, StopAt::None);
                }
                continue;
            }
            if input.peek(syn::token::Bracket) {
                if let Ok(content) = bracket_content(input) {
                    self.scan_token_stream(&content, StopAt::None);
                }
                continue;
            }

            // Track local `use` imports (and shadows) inside macro blocks.
            if input.peek(Token![use]) {
                let fork = input.fork();
                if let Ok(iu) = fork.parse::<ItemUse>() {
                    self.record_use_tree(&iu.tree);
                    input.advance_to(&fork);
                    continue;
                }
            }

            // Parse `if` / `while` conditions with `Expr::parse_without_eager_brace` and reuse
            // `visit_cond_chain` so brace scrutinees and progressive `&& let` arms scope accurately.
            if input.peek(Token![if]) || input.peek(Token![while]) {
                let fork = input.fork();
                let _ = fork.step(|cursor| match cursor.token_tree() {
                    Some((_, next)) => Ok(((), next)),
                    None => Err(cursor.error("eof")),
                });
                if let Ok(cond) = fork.call(Expr::parse_without_eager_brace)
                    && fork.peek(syn::token::Brace)
                {
                    input.advance_to(&fork);
                    let mut cond_shadows = Vec::new();
                    self.visit_cond_chain(&cond, &mut cond_shadows);
                    if let Ok(content) = braced_content(input) {
                        self.with_scope(cond_shadows, |visitor| {
                            visitor.pre_scan_macro_uses(&content);
                            visitor.scan_token_stream(&content, StopAt::None);
                        });
                    }
                    continue;
                }
            }

            // Scan macro-local `let` initializer against the outer scope before binding/shadowing.
            if input.peek(Token![let]) {
                if let Some((name, kind)) = self.try_begin_macro_let(input) {
                    self.scan_token_stream(input, StopAt::Semicolon);
                    let _ = input.parse::<Token![;]>();
                    self.bind(name, kind);
                    continue;
                }
                let _ = input.parse::<Token![let]>();
                continue;
            }

            // Closure inside macro token stream: `[async] [move] |[#[attr]] param[: Ty], ...| body`.
            if (input.peek(Token![async]) || input.peek(Token![move]) || input.peek(Token![|]))
                && let Some(bindings) = try_parse_closure_header(input)
            {
                self.with_scope(bindings, |visitor| {
                    if input.peek(syn::token::Brace) {
                        let fork = input.fork();
                        if let Ok(block) = fork.parse::<Block>() {
                            input.advance_to(&fork);
                            visitor.visit_block(&block);
                        } else if let Ok(content) = braced_content(input) {
                            visitor.pre_scan_macro_uses(&content);
                            visitor.scan_token_stream(&content, StopAt::None);
                        }
                    } else {
                        let fork = input.fork();
                        if let Ok(expr) = fork.parse::<Expr>() {
                            input.advance_to(&fork);
                            visitor.visit_expr(&expr);
                        } else {
                            visitor.scan_token_stream(input, StopAt::CommaOrSemicolon);
                        }
                    }
                });
                continue;
            }

            // Detect `<ident>.data().downcast::<...>()` or `<alias>.downcast::<...>()` inside macros.
            if input.peek(Ident) {
                let fork = input.fork();
                if let Ok(ident) = fork.parse::<Ident>() {
                    let name = ident.to_string();
                    let direct_fork = fork.fork();
                    if self.match_data_downcast_web_event(&direct_fork) {
                        if let Some(event_type) = self.lookup_typed_event(&name) {
                            self.violations.push(Violation {
                                binding: name,
                                event_type: event_type.to_owned(),
                            });
                        }
                    } else if self.match_downcast_web_event(&fork)
                        && let Some(event_type) = self.lookup_data_alias(&name)
                    {
                        self.violations.push(Violation {
                            binding: name,
                            event_type: event_type.to_owned(),
                        });
                    }
                }
            }

            // Advance one token so we never skip over `{ ... }` groups parsed as expressions.
            let _ = input.step(|cursor| match cursor.token_tree() {
                Some((_, next)) => Ok(((), next)),
                None => Err(cursor.error("eof")),
            });
        }
    }

    /// Parses `let <pat> [: <ty>] =`, advances `input` to the start of the RHS, and returns
    /// the pending `(name, kind)` computed against the outer scope (to bind after scanning the RHS).
    fn try_begin_macro_let(&self, input: ParseStream<'_>) -> Option<(String, BindingKind)> {
        let fork = input.fork();
        fork.parse::<Token![let]>().ok()?;
        let pat = Pat::parse_single(&fork).ok()?;
        let name = pat_ident(&pat)?;
        let explicit_ty = if fork.peek(Token![:]) {
            let _ = fork.parse::<Token![:]>();
            fork.parse::<Type>().ok()
        } else {
            None
        };
        fork.parse::<Token![=]>().ok()?;
        let kind = if let Some(ev_ty) = match_macro_data_rhs(&fork)
            .and_then(|src| self.lookup_typed_event(&src).map(ToOwned::to_owned))
        {
            BindingKind::DataAlias(ev_ty)
        } else if let Some(ev_ty) = explicit_ty.as_ref().and_then(typed_event_from_type) {
            BindingKind::TypedEvent(ev_ty)
        } else {
            BindingKind::Shadowed
        };
        input.advance_to(&fork);
        Some((name, kind))
    }

    /// Matches `.data().downcast::<web_sys::Event | imported>()` immediately after an identifier.
    fn match_data_downcast_web_event(&self, input: ParseStream<'_>) -> bool {
        if input.parse::<Token![.]>().is_err() {
            return false;
        }
        let Ok(data_ident) = input.parse::<Ident>() else {
            return false;
        };
        if data_ident != "data" || !input.peek(syn::token::Paren) {
            return false;
        }
        let Ok(empty_args) = paren_content(input) else {
            return false;
        };
        if !empty_args.is_empty() {
            return false;
        }
        self.match_downcast_web_event(input)
    }

    /// Matches `.downcast::<web_sys::Event | imported>()` immediately after a receiver.
    fn match_downcast_web_event(&self, input: ParseStream<'_>) -> bool {
        if input.parse::<Token![.]>().is_err() {
            return false;
        }
        let Ok(downcast_ident) = input.parse::<Ident>() else {
            return false;
        };
        if downcast_ident != "downcast" {
            return false;
        }
        if input.parse::<Token![::]>().is_err() || input.parse::<Token![<]>().is_err() {
            return false;
        }
        let Ok(ty_path) = input.parse::<syn::Path>() else {
            return false;
        };
        if input.parse::<Token![>]>().is_err() {
            return false;
        }
        self.is_web_sys_event_path(&ty_path)
    }

    fn visit_cond_chain(&mut self, expr: &Expr, shadows: &mut Vec<(String, BindingKind)>) {
        match expr {
            Expr::Binary(eb) if matches!(eb.op, BinOp::And(_)) => {
                self.visit_cond_chain(&eb.left, shadows);
                let snapshot = shadows.clone();
                self.with_scope(snapshot, |visitor| {
                    visitor.visit_cond_chain(&eb.right, shadows);
                });
            }
            Expr::Let(el) => {
                self.visit_expr(&el.expr);
                let mut names = Vec::new();
                collect_pat_idents(&el.pat, &mut names);
                for name in names {
                    shadows.push((name, BindingKind::Shadowed));
                }
            }
            Expr::Paren(ep) => self.visit_cond_chain(&ep.expr, shadows),
            Expr::Group(eg) => self.visit_cond_chain(&eg.expr, shadows),
            _ => self.visit_expr(expr),
        }
    }
}

fn braced_content(input: ParseStream<'_>) -> syn::Result<syn::parse::ParseBuffer<'_>> {
    let content;
    braced!(content in input);
    Ok(content)
}

fn paren_content(input: ParseStream<'_>) -> syn::Result<syn::parse::ParseBuffer<'_>> {
    let content;
    parenthesized!(content in input);
    Ok(content)
}

fn bracket_content(input: ParseStream<'_>) -> syn::Result<syn::parse::ParseBuffer<'_>> {
    let content;
    bracketed!(content in input);
    Ok(content)
}

fn collect_use_event_aliases(tree: &UseTree, prefix: &[String], out: &mut HashMap<String, bool>) {
    match tree {
        UseTree::Path(up) => {
            let mut next = prefix.to_vec();
            next.push(up.ident.to_string());
            collect_use_event_aliases(&up.tree, &next, out);
        }
        UseTree::Name(un) => {
            let is_web_sys_event =
                un.ident == "Event" && prefix.last().map(String::as_str) == Some("web_sys");
            out.insert(un.ident.to_string(), is_web_sys_event);
        }
        UseTree::Rename(ur) => {
            let is_web_sys_event =
                ur.ident == "Event" && prefix.last().map(String::as_str) == Some("web_sys");
            out.insert(ur.rename.to_string(), is_web_sys_event);
        }
        UseTree::Group(ug) => {
            for item in &ug.items {
                collect_use_event_aliases(item, prefix, out);
            }
        }
        UseTree::Glob(_) => {}
    }
}

/// Checks whether a macro `let` RHS is `<ident>.data()` (ending at `;` or end of stream).
fn match_macro_data_rhs(input: ParseStream<'_>) -> Option<String> {
    let fork = input.fork();
    let ident = fork.parse::<Ident>().ok()?;
    fork.parse::<Token![.]>().ok()?;
    let method = fork.parse::<Ident>().ok()?;
    if method != "data" || !fork.peek(syn::token::Paren) {
        return None;
    }
    let args = paren_content(&fork).ok()?;
    if !args.is_empty() {
        return None;
    }
    if !fork.is_empty() && !fork.peek(Token![;]) {
        return None;
    }
    Some(ident.to_string())
}

/// Attempts to consume `[async] [move] |[#[attr]] param[: Ty], ...|` and returns bindings.
/// Returns `None` without advancing `input` if it does not match a closure header.
fn try_parse_closure_header(input: ParseStream<'_>) -> Option<Vec<(String, BindingKind)>> {
    let fork = input.fork();
    let _ = fork.parse::<Token![async]>();
    let _ = fork.parse::<Token![move]>();
    if !fork.peek(Token![|]) {
        return None;
    }
    let _ = fork.parse::<Token![|]>();

    let mut bindings = Vec::new();
    while !fork.is_empty() && !fork.peek(Token![|]) {
        if fork.peek(Token![#]) {
            syn::Attribute::parse_outer(&fork).ok()?;
        }
        let pat = Pat::parse_single(&fork).ok()?;
        let kind = if fork.peek(Token![:]) {
            let _ = fork.parse::<Token![:]>();
            let ty: Type = fork.parse().ok()?;
            match typed_event_from_type(&ty) {
                Some(ev_ty) => BindingKind::TypedEvent(ev_ty),
                None => BindingKind::Shadowed,
            }
        } else {
            BindingKind::Shadowed
        };
        if let Some(name) = pat_ident(&pat) {
            bindings.push((name, kind));
        }
        if !fork.peek(Token![|]) {
            fork.parse::<Token![,]>().ok()?;
        }
    }
    if fork.parse::<Token![|]>().is_err() {
        return None;
    }
    input.advance_to(&fork);
    Some(bindings)
}

fn bare_ident_receiver(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Group(g) => bare_ident_receiver(&g.expr),
        Expr::Paren(p) => bare_ident_receiver(&p.expr),
        Expr::Reference(r) => bare_ident_receiver(&r.expr),
        Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
        _ => None,
    }
}

fn event_data_receiver(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Group(g) => event_data_receiver(&g.expr),
        Expr::Paren(p) => event_data_receiver(&p.expr),
        Expr::Reference(r) => event_data_receiver(&r.expr),
        Expr::MethodCall(inner) => {
            if inner.method != "data" || !inner.args.is_empty() {
                return None;
            }
            bare_ident_receiver(&inner.receiver)
        }
        _ => None,
    }
}

fn collect_pat_idents(pat: &Pat, out: &mut Vec<String>) {
    match pat {
        Pat::Ident(pi) => {
            out.push(pi.ident.to_string());
            if let Some((_, subpat)) = &pi.subpat {
                collect_pat_idents(subpat, out);
            }
        }
        Pat::Reference(pr) => collect_pat_idents(&pr.pat, out),
        Pat::Type(pt) => collect_pat_idents(&pt.pat, out),
        Pat::Tuple(pt) => {
            for elem in &pt.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::TupleStruct(pts) => {
            for elem in &pts.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::Struct(ps) => {
            for field in &ps.fields {
                collect_pat_idents(&field.pat, out);
            }
        }
        Pat::Slice(ps) => {
            for elem in &ps.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::Or(po) => {
            for case in &po.cases {
                collect_pat_idents(case, out);
            }
        }
        _ => {}
    }
}

fn pat_ident(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(pi) => Some(pi.ident.to_string()),
        Pat::Reference(pr) => pat_ident(&pr.pat),
        Pat::Type(pt) => pat_ident(&pt.pat),
        _ => None,
    }
}

fn typed_event_from_type(ty: &Type) -> Option<String> {
    match ty {
        Type::Reference(tr) => typed_event_from_type(&tr.elem),
        Type::Group(tg) => typed_event_from_type(&tg.elem),
        Type::Path(tp) => {
            let last = tp.path.segments.last()?;
            let name = last.ident.to_string();
            if is_typed_web_event(&name) {
                return Some(name);
            }
            if name == "Event"
                && let PathArguments::AngleBracketed(ab) = &last.arguments
                && ab.args.len() == 1
                && let Some(GenericArgument::Type(Type::Path(inner))) = ab.args.first()
            {
                let inner_name = inner.path.segments.last()?.ident.to_string();
                if is_typed_event_data(&inner_name) {
                    return Some(format!("Event<{inner_name}>"));
                }
            }
            None
        }
        _ => None,
    }
}

fn fn_bindings(
    inputs: &syn::punctuated::Punctuated<FnArg, Token![,]>,
) -> Vec<(String, BindingKind)> {
    let mut bindings = Vec::new();
    for arg in inputs {
        if let FnArg::Typed(PatType { pat, ty, .. }) = arg
            && let Some(name) = pat_ident(pat)
        {
            let kind = match typed_event_from_type(ty) {
                Some(ev_ty) => BindingKind::TypedEvent(ev_ty),
                None => BindingKind::Shadowed,
            };
            bindings.push((name, kind));
        }
    }
    bindings
}

fn closure_bindings(
    inputs: &syn::punctuated::Punctuated<Pat, Token![,]>,
) -> Vec<(String, BindingKind)> {
    let mut bindings = Vec::new();
    for pat in inputs {
        if let Pat::Type(PatType { pat: inner, ty, .. }) = pat {
            if let Some(name) = pat_ident(inner) {
                let kind = match typed_event_from_type(ty) {
                    Some(ev_ty) => BindingKind::TypedEvent(ev_ty),
                    None => BindingKind::Shadowed,
                };
                bindings.push((name, kind));
            }
        } else if let Some(name) = pat_ident(pat) {
            bindings.push((name, BindingKind::Shadowed));
        }
    }
    bindings
}

impl<'ast> Visit<'ast> for DowncastVisitor {
    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        self.record_use_tree(&node.tree);
        visit::visit_item_use(self, node);
    }

    fn visit_block(&mut self, node: &'ast Block) {
        self.with_scope(Vec::new(), |visitor| {
            // Pre-scan block-local `use` items so imports placed after references still apply.
            for stmt in &node.stmts {
                if let Stmt::Item(Item::Use(iu)) = stmt {
                    visitor.record_use_tree(&iu.tree);
                }
            }
            visit::visit_block(visitor, node);
        });
    }

    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        let mut let_shadows = Vec::new();
        self.visit_cond_chain(&node.cond, &mut let_shadows);
        self.with_scope(let_shadows, |visitor| {
            visitor.visit_block(&node.then_branch);
        });
        if let Some((_, else_expr)) = &node.else_branch {
            self.visit_expr(else_expr);
        }
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        let mut let_shadows = Vec::new();
        self.visit_cond_chain(&node.cond, &mut let_shadows);
        self.with_scope(let_shadows, |visitor| {
            visitor.visit_block(&node.body);
        });
    }

    fn visit_local(&mut self, node: &'ast Local) {
        if let Some(init) = &node.init {
            self.visit_expr(&init.expr);
            if let Some((_, diverge)) = &init.diverge {
                self.visit_expr(diverge);
            }
        }
        if let Some(name) = pat_ident(&node.pat) {
            let explicit_ty = match &node.pat {
                Pat::Type(pt) => Some(pt.ty.as_ref()),
                _ => None,
            };
            let kind = if let Some(init) = &node.init
                && let Some(src) = event_data_receiver(&init.expr)
                && let Some(ev_ty) = self.lookup_typed_event(&src)
            {
                BindingKind::DataAlias(ev_ty.to_owned())
            } else if let Some(ty) = explicit_ty
                && let Some(ev_ty) = typed_event_from_type(ty)
            {
                BindingKind::TypedEvent(ev_ty)
            } else {
                BindingKind::Shadowed
            };
            self.bind(name, kind);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let bindings = fn_bindings(&node.sig.inputs);
        self.with_scope(bindings, |visitor| visit::visit_item_fn(visitor, node));
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        let bindings = fn_bindings(&node.sig.inputs);
        self.with_scope(bindings, |visitor| visit::visit_impl_item_fn(visitor, node));
    }

    fn visit_trait_item_fn(&mut self, node: &'ast TraitItemFn) {
        let bindings = fn_bindings(&node.sig.inputs);
        self.with_scope(bindings, |visitor| {
            visit::visit_trait_item_fn(visitor, node)
        });
    }

    fn visit_expr_closure(&mut self, node: &'ast ExprClosure) {
        let bindings = closure_bindings(&node.inputs);
        self.with_scope(bindings, |visitor| visit::visit_expr_closure(visitor, node));
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        self.check_method_call(node);
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_macro(&mut self, node: &'ast syn::ExprMacro) {
        self.scan_macro(&node.mac);
    }

    fn visit_stmt(&mut self, node: &'ast Stmt) {
        if let Stmt::Macro(sm) = node {
            self.scan_macro(&sm.mac);
        }
        visit::visit_stmt(self, node);
    }
}

fn check_source(source: &str) -> Result<Vec<Violation>, String> {
    let file = syn::parse_file(source).map_err(|err| err.to_string())?;
    let mut visitor = DowncastVisitor::default();
    visitor.with_scope(Vec::new(), |v| {
        // Pre-collect top-level `use` items so imports placed after functions still apply.
        for item in &file.items {
            if let Item::Use(iu) = item {
                v.record_use_tree(&iu.tree);
            }
        }
        v.visit_file(&file);
    });
    Ok(visitor.violations)
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        panic!("failed to read directory {}", dir.display());
    };
    for entry in entries {
        let Ok(entry) = entry else {
            panic!("failed to read directory entry in {}", dir.display());
        };
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_typed_event_downcasts_to_web_sys_event() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.parent().unwrap_or(manifest_dir);
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(crates_dir) else {
        panic!("failed to read crates directory {}", crates_dir.display());
    };
    for entry in entries {
        let Ok(entry) = entry else {
            panic!("failed to read directory entry in {}", crates_dir.display());
        };
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with("ariadyne-") {
            continue;
        }
        let src_dir = path.join("src");
        if src_dir.exists() {
            collect_rs_files(&src_dir, &mut files);
        }
    }
    files.sort();
    assert!(
        files.len() >= 250,
        "expected >= 250 source files across crates/ariadyne-*/src, found {}",
        files.len()
    );

    let mut failures = Vec::new();
    for path in files {
        let Ok(source) = fs::read_to_string(&path) else {
            panic!("failed to read {}", path.display());
        };
        let violations = match check_source(&source) {
            Ok(v) => v,
            Err(err) => panic!("failed to parse {}: {err}", path.display()),
        };
        for v in violations {
            failures.push(format!(
                "{}: `{}` ({}) downcasts to `web_sys::Event`",
                path.display(),
                v.binding,
                v.event_type
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "invalid `web_sys::Event` downcasts on typed Dioxus events:\n{}",
        failures.join("\n")
    );
}

#[test]
fn detects_typed_event_downcasts_in_fns_and_rsx() {
    let bad = r#"
        use web_sys::Event as WebEvent;

        fn f(event: &MouseEvent) -> bool {
            event.data().downcast::<web_sys::Event>().is_some()
        }

        fn generic_ev(event: Event<MouseData>) -> bool {
            event.data().downcast::<web_sys::Event>().is_some()
        }

        fn aliased_data(event: &MouseEvent) -> bool {
            let data = event.data();
            data.downcast::<web_sys::Event>().is_some()
        }

        fn renamed_import(event: &KeyboardEvent) -> bool {
            event.data().downcast::<WebEvent>().is_some()
        }

        fn bare_import(event: &KeyboardEvent) -> bool {
            use web_sys::Event;
            event.data().downcast::<Event>().is_some()
        }

        fn use_after_call(event: &MouseEvent) -> bool {
            let hit = event.data().downcast::<AfterEvent>().is_some();
            use web_sys::Event as AfterEvent;
            hit
        }

        fn g() -> Element {
            rsx! {
                div {
                    onpointerenter: move |event: PointerEvent| {
                        event.data().downcast::<web_sys::Event>();
                    },
                    onfocus: move |#[allow(unused_variables)] _event: FocusEvent| {
                        let data = _event.data();
                        data.downcast::<web_sys::Event>();
                    },
                    onclick: move |event: MouseEvent| {
                        use web_sys::Event as LocalWebEvent;
                        event.data().downcast::<LocalWebEvent>();
                    },
                    onmousedown: move |event: MouseEvent| {
                        let event = event.data().downcast::<web_sys::Event>();
                    },
                    onmouseup: move |event: MouseEvent| {
                        if ready && let event @ Some(_) = payload {}
                        event.data().downcast::<web_sys::Event>();
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if let Some(event) = payload {}
                        while let Some(event) = payload {}
                        event.data().downcast::<web_sys::Event>();
                    },
                    onkeyup: move |event: KeyboardEvent| {
                        let callback = |event: FormEvent| ();
                        event.data().downcast::<web_sys::Event>();
                    },
                    ondoubleclick: move |event: MouseEvent| {
                        let _ = event.data().downcast::<RsxAfterEvent>();
                        use web_sys::Event as RsxAfterEvent;
                    }
                }
            }
        }

        fn if_let_else_restores_outer(event: &MouseEvent, form_opt: Option<FormEvent>) {
            if let Some(event) = form_opt {
                let _ = event.data().downcast::<web_sys::Event>();
            } else {
                let _ = event.data().downcast::<web_sys::Event>();
            }
        }

        fn rsx_if_let_else_restores_outer(event: &MouseEvent, form_opt: Option<FormEvent>) -> Element {
            rsx! {
                if let Some(event) = form_opt {
                    div {
                        onclick: move |_| {
                            event.data().downcast::<web_sys::Event>();
                        }
                    }
                } else {
                    div {
                        onclick: move |_| {
                            event.data().downcast::<web_sys::Event>();
                        }
                    }
                }
            }
        }

        fn fallback_pre_scan_uses(event: &MouseEvent) {
            custom_macro! {
                {
                    event.data().downcast::<FallbackEvent>();
                }
                use web_sys::Event as FallbackEvent;
            }
        }

        fn fallback_closure_semicolon(event: &MouseEvent) {
            custom_macro! {
                |event: FormEvent| @@@;
                event.data().downcast::<web_sys::Event>();
            }
        }

        fn rsx_if_let_chain_else_restores_outer(event: &MouseEvent, form_opt: Option<FormEvent>) -> Element {
            rsx! {
                if let Some(event) = { form_opt } && event.data().downcast::<web_sys::Event>().is_some() {
                    div {}
                } else {
                    div {
                        onclick: move |_| {
                            event.data().downcast::<web_sys::Event>();
                        }
                    }
                }
            }
        }
    "#;

    let violations = match check_source(bad) {
        Ok(v) => v,
        Err(err) => panic!("fixture failed to parse: {err}"),
    };
    assert_eq!(
        violations,
        vec![
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "Event<MouseData>".to_owned(),
            },
            Violation {
                binding: "data".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "KeyboardEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "KeyboardEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "PointerEvent".to_owned(),
            },
            Violation {
                binding: "data".to_owned(),
                event_type: "FocusEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "KeyboardEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "KeyboardEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
            Violation {
                binding: "event".to_owned(),
                event_type: "MouseEvent".to_owned(),
            },
        ]
    );
}

#[test]
fn allows_valid_web_sys_event_and_concrete_downcasts() {
    let good = r#"
        use web_sys::Event;
        use web_sys::Event as WebEvent;

        fn shadowed_import(event: &MouseEvent) -> bool {
            use web_sys::MouseEvent as WebEvent;
            event.data().downcast::<WebEvent>().is_some()
        }

        fn shadowed_import_after(event: &MouseEvent) -> bool {
            let hit = event.data().downcast::<WebEvent>().is_some();
            use web_sys::MouseEvent as WebEvent;
            hit
        }

        fn if_let_branch_shadow(event: &MouseEvent, form_opt: Option<FormEvent>) {
            if let Some(event) = form_opt {
                let _ = event.data().downcast::<web_sys::Event>();
            }
        }

        fn if_let_chain_guard(event: &MouseEvent, form_opt: Option<FormEvent>) {
            if let Some(event) = form_opt && event.data().downcast::<web_sys::Event>().is_some() {}
        }

        fn rsx_if_let_body_shadow(event: &MouseEvent, form_opt: Option<FormEvent>) -> Element {
            rsx! {
                if let Some(event) = form_opt {
                    div {
                        onclick: move |_| {
                            event.data().downcast::<web_sys::Event>();
                        }
                    }
                }
            }
        }

        fn rsx_if_let_chain_brace_scrutinee(event: &MouseEvent, form_opt: Option<FormEvent>) -> Element {
            rsx! {
                if let Some(event) = { form_opt } && event.data().downcast::<web_sys::Event>().is_some() {
                    div {
                        onclick: move |_| {
                            event.data().downcast::<web_sys::Event>();
                        }
                    }
                }
            }
        }

        fn on_form(event: &FormEvent) -> bool {
            let data = event.data();
            data.downcast::<web_sys::Event>().is_some()
        }

        fn on_paste(event: ClipboardEvent) -> bool {
            event.data().downcast::<Event>().is_some()
        }

        fn on_scroll(event: &ScrollEvent) -> bool {
            event.data().downcast::<web_sys::Event>().is_some()
        }

        fn on_selection(event: &SelectionEvent) -> bool {
            event.data().downcast::<web_sys::Event>().is_some()
        }

        fn on_toggle(event: &ToggleEvent) -> bool {
            event.data().downcast::<web_sys::Event>().is_some()
        }

        fn on_click(event: &MouseEvent) -> bool {
            event.data().downcast::<web_sys::MouseEvent>().is_some()
        }

        fn closure_shadow(event: &MouseEvent) {
            let _ = move |event: FormEvent| {
                let _ = event.data().downcast::<web_sys::Event>();
            };
        }

        fn local_shadow(event: &MouseEvent, form: FormEvent) {
            let event: FormEvent = form;
            let _ = event.data().downcast::<web_sys::Event>();
        }

        fn rsx_local_shadow(form: FormEvent) -> Element {
            rsx! {
                div {
                    onclick: move |event: MouseEvent| {
                        let event: FormEvent = form;
                        let _ = event.data().downcast::<web_sys::Event>();
                    }
                }
            }
        }
    "#;

    let violations = match check_source(good) {
        Ok(v) => v,
        Err(err) => panic!("fixture failed to parse: {err}"),
    };
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );
}
