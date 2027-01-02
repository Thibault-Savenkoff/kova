// Language server (`kova lsp`): the editor sends it the text, it answers with
// errors, completion, parameter help, types on hover, definitions, renaming, quick fixes
// and test buttons (LSP protocol).
//
//   editor ──"here is the text"──► kova lsp ──analyze()──► underlined errors
//
// Same lexer, same parser, same type checker as `kova run`: the editor cannot say
// anything different from the compiler.

use std::collections::HashMap;
use std::error::Error;

use lsp_server::{Connection, ErrorCode, Message, Notification, Response};
use lsp_types::*;

use crate::ast::{Block, Expr, ExprKind, File, Function, Part, Pattern, Stmt, Struct, TypeAst};
use crate::diag::Span;
use crate::types::Type;
use crate::lexer::{KEYWORDS, Kind, Token, lex};
use crate::locale::{self, t};
use crate::{analyze, diag, parser, types};

pub fn serve() -> Result<(), Box<dyn Error + Sync + Send>> {
    let (connection, io_threads) = Connection::stdio();
    let capabilities = ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        completion_provider: Some(CompletionOptions { trigger_characters: Some(vec![".".into(), " ".into()]), ..Default::default() }),
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        definition_provider: Some(OneOf::Left(true)),
        inlay_hint_provider: Some(OneOf::Left(true)),
        code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
        rename_provider: Some(OneOf::Left(true)),
        document_formatting_provider: Some(OneOf::Left(true)),
        signature_help_provider: Some(SignatureHelpOptions {
            trigger_characters: Some(vec!["(".into(), ",".into()]),
            ..Default::default()
        }),
        ..Default::default()
    };
    connection.initialize(serde_json::to_value(capabilities)?)?;

    // The text of each open file, as in the editor (even unsaved).
    let mut docs: HashMap<Uri, String> = HashMap::new();
    for msg in &connection.receiver {
        match msg {
            Message::Request(req) => {
                if connection.handle_shutdown(&req)? {
                    break;
                }
                // A message that cannot be read gets an error back; the server keeps going.
                let id = req.id.clone();
                let answer = || -> Result<Response, serde_json::Error> {
                    Ok(match req.method.as_str() {
                    "textDocument/completion" => {
                        let p: CompletionParams = serde_json::from_value(req.params)?;
                        let doc = &p.text_document_position;
                        let path = file_path(&doc.text_document.uri);
                        // A space only asks for the files after `import ` or the types after `x: `; anywhere else it offers nothing.
                        let spaced = p.context.as_ref().and_then(|c| c.trigger_character.as_deref()) == Some(" ");
                        let items = docs.get(&doc.text_document.uri).and_then(|src| {
                            let cursor = offset(src, doc.position);
                            if spaced { import_files(&path, src, cursor).or_else(|| type_names(src, cursor)) } else { Some(completion(&path, src, cursor)) }
                        });
                        Response::new_ok(req.id, items)
                    }
                    "textDocument/hover" => {
                        let p: HoverParams = serde_json::from_value(req.params)?;
                        let doc = &p.text_document_position_params;
                        let path = file_path(&doc.text_document.uri);
                        let shown = docs.get(&doc.text_document.uri).and_then(|src| hover(&path, src, offset(src, doc.position)));
                        Response::new_ok(req.id, shown)
                    }
                    "textDocument/definition" => {
                        let p: GotoDefinitionParams = serde_json::from_value(req.params)?;
                        let doc = &p.text_document_position_params;
                        let uri = &doc.text_document.uri;
                        let place = docs.get(uri).and_then(|src| definition(uri, src, offset(src, doc.position)));
                        Response::new_ok(req.id, place.map(GotoDefinitionResponse::Scalar))
                    }
                    "textDocument/codeAction" => {
                        let p: CodeActionParams = serde_json::from_value(req.params)?;
                        let uri = &p.text_document.uri;
                        let actions = docs.get(uri).map(|src| [add_cases(uri, src, p.range), warning_fixes(uri, src, p.range), type_fixes(uri, src, p.range)].concat());
                        Response::new_ok(req.id, actions)
                    }
                    "textDocument/rename" => {
                        let p: RenameParams = serde_json::from_value(req.params)?;
                        let doc = &p.text_document_position;
                        let uri = &doc.text_document.uri;
                        match docs.get(uri).map(|src| rename(uri, src, offset(src, doc.position), &p.new_name)) {
                            Some(Err(why)) => Response::new_err(req.id, ErrorCode::RequestFailed as i32, why),
                            edit => Response::new_ok(req.id, edit.and_then(Result::ok).flatten()),
                        }
                    }
                    // On save (the extension turns `editor.formatOnSave` on): `kova fmt`.
                    "textDocument/formatting" => {
                        let p: DocumentFormattingParams = serde_json::from_value(req.params)?;
                        Response::new_ok(req.id, docs.get(&p.text_document.uri).map(|src| layout(src)))
                    }
                    // Not in the LSP protocol: the extension asks it to put a ▶ before each `test`.
                    "kova/tests" => {
                        let uri: Uri = serde_json::from_value(req.params["textDocument"]["uri"].clone())?;
                        Response::new_ok(req.id, docs.get(&uri).map(|src| tests(src)))
                    }
                    "textDocument/inlayHint" => {
                        let p: InlayHintParams = serde_json::from_value(req.params)?;
                        let path = file_path(&p.text_document.uri);
                        Response::new_ok(req.id, docs.get(&p.text_document.uri).map(|src| hints(&path, src)))
                    }
                    "textDocument/signatureHelp" => {
                        let p: SignatureHelpParams = serde_json::from_value(req.params)?;
                        let doc = &p.text_document_position_params;
                        let help = docs.get(&doc.text_document.uri).and_then(|src| signature(src, offset(src, doc.position)));
                        Response::new_ok(req.id, help)
                    }
                    _ => Response::new_err(req.id, ErrorCode::MethodNotFound as i32, t!("not_handled")),
                    })
                };
                let response = answer().unwrap_or_else(|e| Response::new_err(id, ErrorCode::InvalidParams as i32, e.to_string()));
                connection.sender.send(response.into())?;
            }
            Message::Notification(n) => {
                let uri = match n.method.as_str() {
                    "textDocument/didOpen" => {
                        let Ok(p) = serde_json::from_value::<DidOpenTextDocumentParams>(n.params) else { continue };
                        docs.insert(p.text_document.uri.clone(), p.text_document.text);
                        p.text_document.uri
                    }
                    "textDocument/didChange" => {
                        // "FULL" sync: each change contains the whole text.
                        let Ok(mut p) = serde_json::from_value::<DidChangeTextDocumentParams>(n.params) else { continue };
                        if let Some(c) = p.content_changes.pop() {
                            docs.insert(p.text_document.uri.clone(), c.text);
                        }
                        p.text_document.uri
                    }
                    "textDocument/didClose" => {
                        let Ok(p) = serde_json::from_value::<DidCloseTextDocumentParams>(n.params) else { continue };
                        docs.remove(&p.text_document.uri);
                        p.text_document.uri
                    }
                    _ => continue,
                };
                let diagnostics = docs.get(&uri).map_or(vec![], |src| errors(&uri, src));
                let params = PublishDiagnosticsParams { uri, diagnostics, version: None };
                connection.sender.send(Notification::new("textDocument/publishDiagnostics".into(), params).into())?;
            }
            Message::Response(_) => {}
        }
    }
    // The thread writing to the editor only stops once the connection is closed.
    drop(connection);
    io_threads.join()?;
    Ok(())
}

// ---- Positions: the editor counts in (line, UTF-16 character), the compiler in bytes ----

fn position(src: &str, byte: usize) -> Position {
    let before = &src[..byte.min(src.len())];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    Position {
        line: before.matches('\n').count() as u32,
        character: before[line_start..].encode_utf16().count() as u32,
    }
}

fn offset(src: &str, p: Position) -> usize {
    let line_start: usize = src.split_inclusive('\n').take(p.line as usize).map(str::len).sum();
    let mut units = 0;
    for (i, c) in src[line_start..].char_indices() {
        if units >= p.character as usize || c == '\n' {
            return line_start + i;
        }
        units += c.len_utf16();
    }
    src.len()
}

/// An error in an imported file is shown on the `import` line that brings it in
/// (or on the first line), with the place where it really is.
/// Then the warnings (only on a program without errors: an error hides uses), greyed out.
fn errors(uri: &Uri, src: &str) -> Vec<Diagnostic> {
    let (tree, info, diags, sources) = analyze(&file_path(uri), src);
    let warnings = match &info {
        Some(info) if diags.is_empty() => crate::warnings(info, &tree, &sources),
        _ => vec![],
    };
    let warned = warnings.iter().map(|(d, grey)| Diagnostic {
        range: Range::new(position(src, d.span.start), position(src, d.span.end)),
        severity: Some(DiagnosticSeverity::WARNING),
        source: Some("kova".into()),
        message: format!("{} — {}{}", d.message, t!("help_prefix"), d.help.as_deref().unwrap_or("")),
        // Greyed out when never used; a `var` that could be `let` is only underlined.
        tags: grey.then(|| vec![DiagnosticTag::UNNECESSARY]),
        ..Default::default()
    });
    let warned: Vec<Diagnostic> = warned.collect();
    diags
        .into_iter()
        .map(|d| {
            // On one line: many editors show a message at the end of its line, where a line break
            // becomes a symbol (`⏎` in VS Code's Error Lens) or cuts the help off.
            let mut message = match d.help {
                Some(help) => format!("{} — {}{help}", d.message, t!("help_prefix")),
                None => d.message,
            };
            let n = diag::file_number(&sources.text, d.span.start);
            let span = if n == 0 {
                d.span
            } else {
                let path = &sources.files[n].0;
                let (line, col) = diag::line_col(&sources.text, d.span.start);
                message = t!("error_in_import", file = path, line = line, col = col, message = message);
                sources.origins[n].expect("an imported file")
            };
            Diagnostic {
                range: Range::new(position(src, span.start), position(src, span.end)),
                severity: Some(DiagnosticSeverity::ERROR),
                source: Some("kova".into()),
                message,
                ..Default::default()
            }
        })
        .chain(warned)
        .collect()
}

/// `file:///home/me/my%20code/main.kova` → `/home/me/my code/main.kova`.
fn file_path(uri: &Uri) -> String {
    let s = uri.as_str();
    let s = s.strip_prefix("file://").unwrap_or(s).as_bytes();
    let mut bytes = vec![];
    let mut i = 0;
    while i < s.len() {
        let hex = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        match (s[i], hex) {
            (b'%', Some(b)) => {
                bytes.push(b);
                i += 3;
            }
            (c, _) => {
                bytes.push(c);
                i += 1;
            }
        }
    }
    // Windows: `/c:/Users/…` → `c:/Users/…`.
    if bytes.len() > 2 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        bytes.remove(0);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `/home/me/my code/main.kova` → `file:///home/me/my%20code/main.kova` (the reverse of `file_path`).
fn file_uri(path: &str) -> Option<Uri> {
    let path = if cfg!(windows) { path.replace('\\', "/") } else { path.to_string() };
    let mut s = String::from("file://");
    // Windows: `c:/Users/…` → `file:///c%3A/Users/…`.
    if path.as_bytes().get(1) == Some(&b':') {
        s.push('/');
    }
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            s.push(b as char);
        } else {
            s += &format!("%{b:02X}");
        }
    }
    s.parse().ok()
}

// ---- What the type checker saw: types on hover, definitions, types in grey ----

/// The type checker's table for this text (`None` while it doesn't read: a syntax error).
fn info(path: &str, src: &str) -> Option<(File, types::Info, diag::Sources)> {
    let (file, info, _, sources) = analyze(path, src);
    Some((file, info?, sources))
}

/// The name under the cursor, in this file (the imported files come after it in the text).
/// `at` in `g.put(7) at(1)` or `fn put(v: Int) at(i: Int)`: the message is known by its first part.
fn first_part(src: &str, cursor: usize) -> usize {
    let tokens = lex(src).0;
    let Some(mut k) = tokens.iter().position(|t| t.span.start <= cursor && cursor < t.span.end && t.kind == Kind::Ident) else {
        return cursor;
    };
    while let Some((previous, _)) = previous_part(&tokens, k) {
        k = previous;
    }
    tokens[k].span.start
}

/// The part before the one named at `tokens[k]` (`put` before `at` in `put(7) at(`), with its
/// number of arguments, if `tokens[k - 1]` is its `)`.
fn previous_part(tokens: &[Token], k: usize) -> Option<(usize, u32)> {
    if k < 2 || tokens[k - 1].kind != Kind::Sym(")") {
        return None;
    }
    let (mut depth, mut args) = (0, 1);
    let open = (0..k - 1).rev().find(|&j| {
        match tokens[j].kind {
            Kind::Sym(")") => depth += 1,
            Kind::Sym("(") if depth == 0 => return true,
            Kind::Sym("(") => depth -= 1,
            Kind::Sym(",") if depth == 0 => args += 1,
            _ => {}
        }
        false
    })?;
    (open >= 1 && matches!(tokens[open - 1].kind, Kind::Ident | Kind::Keyword(_))).then_some((open - 1, args))
}

fn seen_at<'a>(info: &'a types::Info, src: &str, cursor: usize) -> Option<&'a types::Seen> {
    let under = |s: &Span| s.start <= cursor && cursor < s.end && s.end <= src.len();
    info.seen.iter().filter(|s| under(&s.span)).min_by_key(|s| s.span.end - s.span.start)
}

/// Hovering: what the name is (`rex: Dog`, `fn bark(self) -> String`), otherwise the type
/// of the smallest expression under the cursor (`a + b` → `Int`).
fn hover(path: &str, src: &str, cursor: usize) -> Option<Hover> {
    let (_, info, _) = info(path, src)?;
    let text = match seen_at(&info, src, first_part(src, cursor)) {
        Some(s) => s.text.clone(),
        None => {
            let under = |s: &Span| s.start <= cursor && cursor < s.end && s.end <= src.len();
            let id = (0..info.spans.len()).filter(|&i| under(&info.spans[i])).min_by_key(|&i| info.spans[i].end - info.spans[i].start)?;
            match &info.types[id] {
                Type::Error | Type::Unit => return None,
                t => t.text(),
            }
        }
    };
    Some(Hover {
        contents: HoverContents::Markup(MarkupContent { kind: MarkupKind::Markdown, value: format!("```kova\n{text}\n```") }),
        range: None,
    })
}

/// Ctrl+click: where the name under the cursor is declared, maybe in an imported file.
fn definition(uri: &Uri, src: &str, cursor: usize) -> Option<Location> {
    let (_, info, sources) = info(&file_path(uri), src)?;
    location(uri, &sources, seen_at(&info, src, first_part(src, cursor))?.decl)
}

/// Where `span` is: in this file (`uri`) or in a file it imports.
fn location(uri: &Uri, sources: &diag::Sources, span: Span) -> Option<Location> {
    let k = sources.file_of(span.start);
    let (start, text) = (sources.files[k].1, sources.file_text(k));
    let uri = if k == 0 { uri.clone() } else { file_uri(&sources.files[k].0)? };
    Some(Location::new(uri, Range::new(position(text, span.start - start), position(text, span.end - start))))
}

/// F2: the new name everywhere the name under the cursor is used, in this file and the files it
/// imports. `Err`: why the new name is refused.
fn rename(uri: &Uri, src: &str, cursor: usize, new: &str) -> Result<Option<WorkspaceEdit>, String> {
    let Some((_, info, sources)) = info(&file_path(uri), src) else { return Ok(None) };
    let Some(seen) = seen_at(&info, src, cursor) else { return Ok(None) };
    // `geo.distance`: only `distance` changes.
    let written = &sources.text[seen.span.start..seen.span.end];
    let old = written.rsplit('.').next().unwrap_or(written);
    if old == "self" {
        return Err(t!("rename_self"));
    }
    let capital = |w: &str| w.starts_with(char::is_uppercase);
    let first = new.chars().next();
    if !new.chars().all(is_word) || first.is_none_or(|c| c.is_ascii_digit()) || capital(new) != capital(old) || KEYWORDS.contains(&new) {
        return Err(t!("rename_invalid", name = new));
    }
    let mut changes: HashMap<Uri, Vec<TextEdit>> = HashMap::new();
    let mut done = vec![];
    for s in info.seen.iter().filter(|s| s.decl == seen.decl) {
        let span = Span::new(s.span.end.saturating_sub(old.len()), s.span.end);
        if done.contains(&span) || sources.text.get(span.start..span.end) != Some(old) {
            continue;
        }
        done.push(span);
        if let Some(place) = location(uri, &sources, span) {
            changes.entry(place.uri).or_default().push(TextEdit::new(place.range, new.into()));
        }
    }
    Ok(Some(WorkspaceEdit { changes: Some(changes), ..Default::default() }))
}

/// The light bulb on a `match` that forgets cases: "Add the missing cases", each as `Case => {}`.
fn add_cases(uri: &Uri, src: &str, range: Range) -> Vec<CodeActionOrCommand> {
    let (from, to) = (offset(src, range.start), offset(src, range.end));
    let Some((_, info, _)) = info(&file_path(uri), src) else { return vec![] };
    let around = (info.matches.iter())
        .filter(|(s, cases)| !cases.is_empty() && s.end <= src.len() && s.start <= to && from <= s.end)
        .min_by_key(|(s, _)| s.end - s.start);
    let Some((span, cases)) = around else { return vec![] };
    let close = span.end - 1;
    let line = src[..close].rfind('\n').map_or(0, |i| i + 1);
    let indent: String = src[line..].chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    let arms: String = cases.iter().map(|c| format!("{indent}    {c} => {{}}\n")).collect();
    // The `}` alone on its line: the cases go above it; `match s { … }` on one line: before it.
    let (at, text) = if src[line..close].trim().is_empty() { (line, arms) } else { (close, format!("\n{arms}{indent}")) };
    let edit = TextEdit::new(Range::new(position(src, at), position(src, at)), text);
    vec![CodeActionOrCommand::CodeAction(CodeAction {
        title: t!("action_add_cases"),
        kind: Some(CodeActionKind::QUICKFIX),
        edit: Some(WorkspaceEdit { changes: Some(HashMap::from([(uri.clone(), vec![edit])])), ..Default::default() }),
        is_preferred: Some(true),
        ..Default::default()
    })]
}

/// The light bulb on a `let` without its type: writes the value's type after the name.
fn type_fixes(uri: &Uri, src: &str, range: Range) -> Vec<CodeActionOrCommand> {
    let (from, to) = (offset(src, range.start), offset(src, range.end));
    // The `let`s of functions come from the checker, the constants from the parser.
    let mut untyped = tree(src).untyped;
    untyped.extend(info(&file_path(uri), src).map(|(_, i, _)| i.untyped).unwrap_or_default());
    // Anywhere on the `let`'s line, not only on the name.
    let line_of = |at: usize| src[..at.min(src.len())].matches('\n').count();
    untyped
        .iter()
        .filter(|(s, _)| s.end <= src.len() && line_of(s.start) >= line_of(from) && line_of(s.start) <= line_of(to))
        .map(|(s, ty)| {
            let at = position(src, s.end);
            CodeActionOrCommand::CodeAction(CodeAction {
                title: t!("action_type", name = &src[s.start..s.end], type = ty),
                kind: Some(CodeActionKind::QUICKFIX),
                edit: Some(WorkspaceEdit {
                    changes: Some(HashMap::from([(uri.clone(), vec![TextEdit::new(Range::new(at, at), format!(": {ty}"))])])),
                    ..Default::default()
                }),
                is_preferred: Some(true),
                ..Default::default()
            })
        })
        .collect()
}

/// The light bulb on a warning (PLAN Part 4 "Unused names"): `_` for a name never used, `let`
/// for a `var` that never changes, no line for an `import` never used.
fn warning_fixes(uri: &Uri, src: &str, range: Range) -> Vec<CodeActionOrCommand> {
    let (from, to) = (offset(src, range.start), offset(src, range.end));
    let (tree, info, diags, sources) = analyze(&file_path(uri), src);
    let Some(info) = info.filter(|_| diags.is_empty()) else { return vec![] };
    let near = |s: &Span| s.end <= src.len() && s.start <= to && from <= s.end;
    let action = |title: String, (a, b): (usize, usize), text: &str| {
        let edit = TextEdit::new(Range::new(position(src, a), position(src, b)), text.to_string());
        CodeActionOrCommand::CodeAction(CodeAction {
            title,
            kind: Some(CodeActionKind::QUICKFIX),
            edit: Some(WorkspaceEdit { changes: Some(HashMap::from([(uri.clone(), vec![edit])])), ..Default::default() }),
            is_preferred: Some(true),
            ..Default::default()
        })
    };
    let mut fixes = vec![];
    for (s, name) in info.unused.iter().filter(|(s, _)| near(s)) {
        fixes.push(action(t!("action_underscore", name = name), (s.start, s.end), "_"));
    }
    for (s, name) in info.fixed.iter().filter(|(s, _)| near(s)) {
        if let Some(before) = src[..s.start].trim_end().strip_suffix("var") {
            fixes.push(action(t!("action_let", name = name), (before.len(), before.len() + 3), "let"));
        }
    }
    for (s, _) in crate::unused_imports(&tree, &sources).iter().filter(|(s, _)| near(s)) {
        let line = src[..s.start].rfind('\n').map_or(0, |i| i + 1);
        let end = src[s.end..].find('\n').map_or(src.len(), |i| s.end + i + 1);
        fixes.push(action(t!("action_remove_import"), (line, end), ""));
    }
    fixes
}

/// The whole text laid out by `kova fmt`, as one change; none if it is already, or doesn't read.
fn layout(src: &str) -> Vec<TextEdit> {
    match crate::format::format(src) {
        Some(tidy) if tidy != src => vec![TextEdit::new(Range::new(Position::new(0, 0), position(src, src.len())), tidy)],
        _ => vec![],
    }
}

/// Each `test`: its name and where it is written. The extension puts a ▶ in the margin there,
/// which runs `kova test file "name"`.
fn tests(src: &str) -> Vec<serde_json::Value> {
    (tree(src).tests.iter())
        .map(|t| serde_json::json!({ "name": t.name, "range": Range::new(position(src, t.span.start), position(src, t.span.end)) }))
        .collect()
}

/// The types nobody wrote, in grey after the name: `for score in scores` → `score: Int`.
fn hints(path: &str, src: &str) -> Vec<InlayHint> {
    let Some((_, info, _)) = info(path, src) else { return vec![] };
    (info.hints.iter())
        .filter(|(s, t)| s.end <= src.len() && *t != Type::Error)
        .map(|(s, t)| InlayHint {
            position: position(src, s.end),
            label: InlayHintLabel::String(format!(": {}", t.text())),
            kind: Some(InlayHintKind::TYPE),
            text_edits: None,
            tooltip: None,
            padding_left: None,
            padding_right: None,
            data: None,
        })
        .collect()
}

// ---- Level 3 completion: after `.`, and the fields of `Dog {` ----

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `rex.na|`: the fields and methods of `rex`'s type. `None` when the cursor is not after a `.`.
fn completion(path: &str, src: &str, cursor: usize) -> Vec<CompletionItem> {
    let mut items = (import_files(path, src, cursor))
        .or_else(|| starts_case(src, cursor).then(|| match_cases(path, src, cursor)).flatten())
        .or_else(|| next_parts(path, src, cursor))
        .or_else(|| nested_cases(path, src, cursor))
        .or_else(|| members(path, src, cursor))
        .or_else(|| literal_fields(path, src, cursor))
        .or_else(|| match_cases(path, src, cursor))
        .or_else(|| promised(path, src, cursor))
        .or_else(|| type_names(src, cursor))
        .unwrap_or_else(|| complete(src, cursor));
    parts_snippets(&mut items);
    call_snippets(&mut items);
    items
}

/// A function that takes arguments is offered with its parenthesis, `play($1)`: the cursor goes
/// inside and the parameter bubble opens. One without arguments stays bare (`rex.sound`), and so
/// does a method with only `self`.
fn call_snippets(items: &mut [CompletionItem]) {
    for item in items.iter_mut().filter(|i| i.insert_text.is_none() && i.kind == Some(CompletionItemKind::FUNCTION)) {
        let Some((head, rest)) = item.detail.as_deref().and_then(|d| d.strip_prefix("fn ")).and_then(|d| d.split_once('(')) else { continue };
        let params = rest.split(')').next().unwrap_or("");
        let own = head.rsplit('.').next().unwrap_or(head);
        if own != item.label || params.is_empty() || ["self", "var self", "move self"].contains(&params) {
            continue;
        }
        item.insert_text = Some(format!("{}($1)", item.label));
        item.insert_text_format = Some(InsertTextFormat::SNIPPET);
        item.command = Some(Command::new(String::new(), "editor.action.triggerParameterHints".into(), None));
    }
}

/// A keyword message `put(…) at(…)` is offered as `put($1) at($2)`: the cursor goes to each argument.
fn parts_snippets(items: &mut [CompletionItem]) {
    for item in items.iter_mut().filter(|i| i.insert_text.is_none() && i.label.contains("(…)")) {
        // `put`, ` at`, ``: each piece after the first follows an argument.
        let pieces = item.label.split("(…)").enumerate();
        item.insert_text = Some(pieces.map(|(i, piece)| if i == 0 { piece.into() } else { format!("(${i}){piece}") }).collect());
        item.insert_text_format = Some(InsertTextFormat::SNIPPET);
        // No `(` is typed: the parameter bubble is asked for, it then follows the cursor.
        item.command = Some(Command::new(String::new(), "editor.action.triggerParameterHints".into(), None));
    }
}

/// `ui.run(…) ` or `web.serve(8080) w`: the parts that may follow those written, optional ones
/// included (`width(…)`, `height(…)`; `workers(…)`, `log(…)`). `None` when the cursor does not
/// follow a call's `)` on the same line.
fn next_parts(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let start = src[..cursor].trim_end_matches(is_word).len();
    let call = src[..start].trim_end_matches([' ', '\t']);
    if call.len() == start || !call.ends_with(')') {
        return None;
    }
    // A name typed after the `)` stands for the next part: its parts already written lead to it.
    let tokens = lex(&format!("{call} x")).0;
    let mut k = tokens.iter().rposition(|t| t.kind == Kind::Ident && t.span.start == call.len() + 1)?;
    let mut written = vec![];
    while let Some((previous, _)) = previous_part(&tokens, k) {
        k = previous;
        written.insert(0, &call[tokens[k].span.start..tokens[k].span.end]);
    }
    if written.is_empty() {
        return None;
    }
    // `web.serve(`: the module's own name, whatever alias the file gives it.
    let alias = k.checked_sub(2).filter(|&j| tokens[j + 1].kind == Kind::Sym(".")).map(|j| &call[tokens[j].span.start..tokens[j].span.end]);
    let module = alias.and_then(|a| tree(src).imports.into_iter().find(|i| i.alias.text == a)).map(|i| i.module.text);
    let first = module.map_or(written[0].to_string(), |m| format!("{m}.{}", written[0]));
    // Every message starting with that name, as the list of its parts, and how it is shown.
    let end = cursor + src[cursor..].len() - src[cursor..].trim_start_matches(is_word).len();
    let (file, _, _, _) = analyze(path, &format!("{}{}", &src[..start], &src[end..]));
    let mut messages: Vec<(Vec<String>, String)> = (types::LIBRARY.iter())
        .map(|(n, text)| (n.trim_end_matches("(…)").split("(…) ").map(String::from).collect(), text.to_string()))
        .collect();
    let methods = file.structs.iter().flat_map(|s| &s.methods).chain(file.interfaces.iter().flat_map(|i| i.methods.iter().map(|(m, _)| m)));
    for f in file.functions.iter().chain(methods) {
        messages.push((f.parts().into_iter().map(|(n, _)| n.to_string()).collect(), heading(f).0));
    }
    let mut items: Vec<CompletionItem> = vec![];
    for (parts, text) in messages.iter().filter(|(p, _)| p[0] == first) {
        // The written parts, in this order, perhaps with optional ones left out between them.
        let mut at = 0;
        let fits = written[1..].iter().all(|w| parts[at + 1..].iter().position(|p| p == w).map(|i| at += i + 1).is_some());
        for part in parts.iter().skip(at + 1).filter(|_| fits) {
            if !items.iter().any(|i| i.label == format!("{part}(…)")) {
                items.push(CompletionItem {
                    label: format!("{part}(…)"),
                    kind: Some(CompletionItemKind::FUNCTION),
                    detail: Some(text.clone()),
                    ..Default::default()
                });
            }
        }
    }
    Some(items)
}

/// Where a type is written (`x: |`, `-> |`, `Int or |`, `List<|`, `struct Dog : |`): the types, not
/// the functions and variables. Generic ones come with their `<>` and the cursor inside.
fn type_names(src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let before = src[..cursor].trim_end_matches(is_word).trim_end();
    let line = before.rsplit('\n').next().unwrap_or("");
    // `a := b` and `x ?: y` are not types; `:` alone and `->` are, and so is what follows `or`, `<`, `any`.
    let typed = (before.ends_with(':') && !before.ends_with(":="))
        || before.ends_with("->")
        || before.ends_with('<')
        || (line.ends_with(" or") && line.contains("->"))
        || line.ends_with(" any")
        || [": var", ": move"].iter().any(|w| line.ends_with(w));
    if !typed || (before.ends_with('<') && !line.trim_end().trim_end_matches('<').ends_with(is_word)) {
        return None;
    }
    let file = tree(src);
    let item = |label: &str, kind, detail: &str, insert: Option<String>| CompletionItem {
        label: label.into(),
        kind: Some(kind),
        detail: Some(detail.into()),
        insert_text_format: insert.as_ref().map(|_| InsertTextFormat::SNIPPET),
        insert_text: insert,
        ..Default::default()
    };
    let mut items = vec![];
    for name in ["Int", "Float", "Bool", "Char", "String", "BigInt", "Date", "DateTime", "Weekday", "Nothing"] {
        items.push(item(name, CompletionItemKind::CLASS, "type", None));
    }
    items.push(item("List", CompletionItemKind::CLASS, "List<T>", Some("List<$1>".into())));
    items.push(item("Set", CompletionItemKind::CLASS, "Set<T>", Some("Set<$1>".into())));
    items.push(item("Map", CompletionItemKind::CLASS, "Map<K, V>", Some("Map<$1, $2>".into())));
    for s in &file.structs {
        let generic = !s.generics.is_empty();
        let insert = generic.then(|| format!("{}<{}>", s.name.text, (1..=s.generics.len()).map(|i| format!("${i}")).collect::<Vec<_>>().join(", ")));
        let kind = if s.variants.is_some() { CompletionItemKind::ENUM } else { CompletionItemKind::STRUCT };
        items.push(item(&s.name.text, kind, &written(s), insert));
    }
    for i in &file.interfaces {
        items.push(item(&i.name.text, CompletionItemKind::INTERFACE, "interface", None));
    }
    for t in types::MODULE_TYPES {
        let (module, name) = t.split_once('.').unwrap_or(("", t));
        if let Some(i) = file.imports.iter().find(|i| i.module.text == module) {
            items.push(item(&format!("{}.{name}", i.alias.text), CompletionItemKind::CLASS, "type", None));
        }
    }
    Some(items)
}

fn members(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let dot = src[..cursor].trim_end_matches(is_word).strip_suffix('.')?.len();
    let before = &src[..dot];
    if let Some(items) = statics(path, src, &before[before.trim_end_matches(|c: char| is_word(c) || c == '.').len()..]) {
        return Some(items);
    }
    // `1.5` being typed: a number, not a method.
    let digits = before.trim_end_matches(|c: char| c.is_ascii_digit());
    if digits.len() < before.len() && !digits.ends_with(is_word) && !digits.ends_with('.') {
        return Some(vec![]);
    }
    // The text without `.na`: `rex` alone reads (and only gives an error the editor won't show).
    let end = src.len() - src[cursor..].trim_start_matches(is_word).len();
    let cut = format!("{before}{}", &src[end..]);
    let Some((file, info, _)) = info(path, &cut) else { return Some(vec![]) };
    // `a + rex.`: the smallest expression ending at the `.` (`rex`, not `a + rex`).
    let id = (0..info.spans.len())
        .filter(|&i| info.spans[i].end == dot && info.spans[i].start < dot)
        .min_by_key(|&i| dot - info.spans[i].start);
    Some(id.map_or(vec![], |id| members_of(&file, &info.types[id], cut.len())))
}

/// `geo.` → what the module `geometry` shows; `Dog.` or `geo.Shape.` → the type's static
/// functions and variants. `None` when `chain` (`geo`, `geo.Shape`, `rex.owner`) is a value.
fn statics(path: &str, src: &str, chain: &str) -> Option<Vec<CompletionItem>> {
    let parts: Vec<&str> = chain.split('.').collect();
    // `sqlite.`: the functions of an `extern` block (PLAN Part 4 "`extern`, step 1").
    if let ([first], Some(e)) = (parts.as_slice(), tree(src).externs.iter().find(|e| e.name.text == parts[0])) {
        let prefix = format!("{first}.");
        let items = e.functions.iter().map(|(f, ..)| CompletionItem {
            label: f.name.text[prefix.len()..].to_string(),
            kind: Some(CompletionItemKind::FUNCTION),
            detail: Some(heading(f).0),
            ..Default::default()
        });
        let structs = e.structs.iter().map(|s| CompletionItem {
            label: s.name.text[prefix.len()..].to_string(),
            kind: Some(CompletionItemKind::STRUCT),
            detail: Some(format!("struct {}", s.name.text)),
            ..Default::default()
        });
        return Some(structs.chain(items).collect());
    }
    let module = tree(src).imports.into_iter().find(|i| i.alias.text == parts[0]).map(|i| i.module.text);
    let name = match (&module, parts.as_slice()) {
        (Some(m), [_]) => m.clone(),
        (Some(m), [_, ty]) if ty.starts_with(char::is_uppercase) => format!("{m}.{ty}"),
        (None, [ty]) if ty.starts_with(char::is_uppercase) => ty.to_string(),
        _ => return None,
    };
    let (file, _, _, _) = analyze(path, src);
    let hidden = |n: &str| file.private.iter().any(|(p, at)| p == n && at.start > src.len());
    let item = |label: &str, kind, detail: String| CompletionItem {
        label: label.into(),
        kind: Some(kind),
        detail: Some(detail),
        ..Default::default()
    };
    let mut items = vec![];
    // `threads.Channel<Int>.`.
    let made = match chain.split('<').next().unwrap_or("") {
        "threads.Channel" => vec![("new", "threads.Channel<T>.new"), ("limited", "threads.Channel<T>.limited(most: Int)")],
        "threads.Shared" => vec![("new", "threads.Shared<T>.new(value: T)")],
        _ => vec![],
    };
    if !made.is_empty() {
        return Some(made.into_iter().map(|(n, d)| item(n, CompletionItemKind::FUNCTION, d.to_string())).collect());
    }
    // `web.`: Kova's own module, nothing to read.
    if parts.len() == 1 && types::MODULES.contains(&name.as_str()) {
        let prefix = format!("{name}.");
        // `serve(…) log(…)` is not offered: `serve` is, and its other parts can follow.
        let optional = |n: &str| n.contains(" log(") || n.contains(" workers(");
        for (n, text) in types::LIBRARY.iter().filter(|(n, _)| n.starts_with(&prefix) && !optional(n)) {
            items.push(item(&n[prefix.len()..], CompletionItemKind::FUNCTION, text.to_string()));
        }
        for t in types::MODULE_TYPES.iter().filter(|t| t.starts_with(&prefix)) {
            items.push(item(&t[prefix.len()..], CompletionItemKind::STRUCT, t.to_string()));
        }
        // A module partly written in Kova (`src/library`) goes on with its own names.
        if types::bundled(&name).is_none() {
            return Some(items);
        }
    }
    if parts.len() == 1 && module.is_some() {
        // Its own names: `geometry.distance`, not the methods `geometry.Point.length`.
        let prefix = format!("{name}.");
        let own = |n: &str| n.strip_prefix(&prefix).is_some_and(|rest| !rest.contains('.')) && !hidden(n);
        for f in file.functions.iter().filter(|f| own(&f.name.text)) {
            items.push(item(&f.name.text[prefix.len()..], CompletionItemKind::FUNCTION, types::heading_text(f).replacen(&prefix, "", 1)));
        }
        for s in file.structs.iter().filter(|s| own(&s.name.text)) {
            let (kind, word) = if s.variants.is_some() { (CompletionItemKind::ENUM, "enum") } else { (CompletionItemKind::STRUCT, "struct") };
            items.push(item(&s.name.text[prefix.len()..], kind, format!("{word} {}", s.name.text)));
        }
        for i in file.interfaces.iter().filter(|i| own(&i.name.text)) {
            items.push(item(&i.name.text[prefix.len()..], CompletionItemKind::INTERFACE, format!("interface {}", i.name.text)));
        }
        return Some(items);
    }
    if let t @ (types::Type::Date | types::Type::DateTime) = types::primitive(&name).unwrap_or(types::Type::Unit) {
        let made = types::date_forms(&t).iter().map(|(f, _)| item(f, CompletionItemKind::FUNCTION, format!("{name}.{f} -> {name}")));
        return Some(made.collect());
    }
    if let Some(cases) = [("web.Log", &["All", "Start", "Off"][..]), ("log.Level", &["Debug", "Info", "Warning", "Error"])].iter().find(|(n, _)| *n == name).map(|(_, c)| c) {
        return Some(cases.iter().map(|v| item(v, CompletionItemKind::ENUM_MEMBER, format!("{name}.{v}"))).collect());
    }
    if name == "web.Answer" {
        let mut made: Vec<CompletionItem> =
            types::ANSWER_MAKERS.iter().map(|(f, p)| item(f, CompletionItemKind::FUNCTION, format!("web.Answer.{f}({}) -> web.Answer", p.text()))).collect();
        made.push(item("json", CompletionItemKind::FUNCTION, "web.Answer.json(value) -> web.Answer".into()));
        return Some(made);
    }
    if name == "web.Request" {
        return Some(types::REQUEST_STARTS.iter().map(|f| item(f, CompletionItemKind::FUNCTION, format!("web.Request.{f}(url: String) -> web.Request"))).collect());
    }
    let s = file.structs.iter().find(|s| s.name.text == name)?;
    let statics = s.methods.iter().filter(|m| m.receiver.is_none() && !hidden(&types::method_name(&name, &m.name.text)));
    items.extend(statics.map(|m| item(&m.name.text, CompletionItemKind::FUNCTION, types::heading_text(m))));
    if s.variants.is_none() {
        items.push(item("from_json", CompletionItemKind::FUNCTION, format!("{name}.from_json(text: String) -> {name} or JsonError")));
    }
    for v in s.variants.iter().flatten() {
        let fields: Vec<String> = v.fields.iter().map(|f| format!("{}: {}", f.name.text, f.ty_text())).collect();
        let shown = if fields.is_empty() { v.name.text.clone() } else { format!("{}({})", v.name.text, fields.join(", ")) };
        items.push(item(&v.name.text, CompletionItemKind::ENUM_MEMBER, shown));
    }
    Some(items)
}

/// `import ge|`: the `.kova` files next to this one, not imported yet.
fn import_files(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let line = src[..cursor].rsplit('\n').next().unwrap_or("");
    let typed = line.trim_start().strip_prefix("import ")?.trim_start();
    if !typed.chars().all(|c| is_word(c) || c == '.') {
        return None;
    }
    // `import shapes.ci|`: the files of `shapes/`, from the program's folder.
    let file = tree(src);
    let (folders, _) = typed.rsplit_once('.').unwrap_or(("", typed));
    let prefix = if folders.is_empty() { String::new() } else { format!("{folders}.") };
    let dir = folders.split('.').filter(|f| !f.is_empty()).fold(crate::program_folder(path, &file.imports), |d, f| d.join(f));
    let me = std::path::Path::new(path);
    let taken: Vec<String> = file.imports.into_iter().map(|i| i.module.text).filter(|m| m != typed).collect();
    // A folder that cannot be read (a file not saved yet): Kova's own modules all the same.
    let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    entries.sort();
    let name = |p: &std::path::Path| Some(p.file_stem()?.to_str()?.to_string());
    let kova = |p: &std::path::Path| p.extension().is_some_and(|x| x == "kova");
    let mut items: Vec<CompletionItem> = if folders.is_empty() {
        (types::MODULES.iter().filter(|m| !taken.iter().any(|t| t == *m)))
            .map(|m| CompletionItem { label: m.to_string(), kind: Some(CompletionItemKind::MODULE), detail: Some(t!("module_detail")), ..Default::default() })
            .collect()
    } else {
        vec![]
    };
    // A `.kova` file of the program: shown as a file, apart from Kova's own modules.
    for n in entries.iter().filter(|p| kova(p) && p.as_path() != me).filter_map(|p| name(p)).filter(|n| !taken.contains(&format!("{prefix}{n}"))) {
        let shown = format!("{}{n}", prefix.replace('.', "/"));
        items.push(CompletionItem { detail: Some(t!("file_module_detail", name = shown)), label: n, kind: Some(CompletionItemKind::FILE), ..Default::default() });
    }
    // A folder holding `.kova` files: `shapes`, then `.` opens its files.
    let holds = |d: &std::path::Path| std::fs::read_dir(d).is_ok_and(|r| r.flatten().any(|e| kova(&e.path())));
    for n in entries.iter().filter(|p| p.is_dir() && holds(p)).filter_map(|p| Some(p.file_name()?.to_str()?.to_string())) {
        items.push(CompletionItem {
            label: n,
            kind: Some(CompletionItemKind::FOLDER),
            command: Some(Command::new(String::new(), "type".into(), Some(vec![serde_json::json!({ "text": "." })]))),
            ..Default::default()
        });
    }
    Some(items)
}

/// A `.` that no value comes before, where a case goes.
fn starts_case(src: &str, cursor: usize) -> bool {
    let word = src[..cursor].trim_end_matches(is_word);
    word.strip_suffix('.').is_some_and(|b| b.trim_end_matches([' ', '\t']).ends_with(['\n', '{', ',']))
}

/// In `match shape {`, where a case goes: the cases not handled yet.
fn match_cases(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    // Without the name being typed (and its dot, which stays in the text), the `match` reads.
    let word = src[..cursor].trim_end_matches(is_word).len();
    let dotted = src[..word].ends_with('.');
    let start = word - dotted as usize;
    // The dot would join its line to the one above: a name of the same length does not.
    let (before, k) = opened(&format!("{}X{}", &src[..start], &src[word..]), cursor + !dotted as usize)?;
    let brace = before[k].span.start;
    let end = src.len() - src[cursor..].trim_start_matches(is_word).len();
    let (_, info, _) = info(path, &format!("{}{}", &src[..start], &src[end..]))?;
    // The `match` whose `{` this is: the first `{` after its subject.
    let first_brace = |span: &Span| before.iter().find(|t| t.kind == Kind::Sym("{") && t.span.start > span.start).map(|t| t.span.start);
    let (_, cases) = info.matches.iter().find(|(span, _)| first_brace(span) == Some(brace))?;
    Some(
        cases
            .iter()
            .map(|c| if dotted { c.trim_start_matches('.') } else { c })
            .map(|c| CompletionItem {
                label: c.to_string(),
                kind: Some(CompletionItemKind::ENUM_MEMBER),
                insert_text: Some(case_snippet(c)),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                ..Default::default()
            })
            .collect(),
    )
}

/// `err(error) => ` is offered as `err(${1:error}) => `: the cursor goes between the parentheses,
/// the names to replace selected. `$` and `}` are escaped for the snippet.
fn case_snippet(case: &str) -> String {
    let escaped = |t: &str| t.replace('\\', "\\\\").replace('$', "\\$").replace('}', "\\}");
    match case.split_once('(') {
        Some((name, rest)) => format!("{}(${{1:{}}}) => ", escaped(name), escaped(rest.strip_suffix(')').unwrap_or(rest))),
        None => format!("{} => ", escaped(case)),
    }
}

/// `err(.` or `.Plain(.Circle(`: inside the parentheses of a case, the variants of the value held
/// there (`sound.Error` in `err(…)` of a `sound.Error` result). `None` anywhere else.
fn nested_cases(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let word = src[..cursor].trim_end_matches(is_word).len();
    let dotted = src[..word].ends_with('.');
    let line_start = src[..cursor].rfind('\n').map_or(0, |n| n + 1);
    let head = src[line_start..word - dotted as usize].trim_start();
    if head.contains("=>") || !head.contains('(') {
        return None;
    }
    // `err(.Plain(`: each open parenthesis with the word before it and the argument we are in.
    let mut path_in: Vec<(String, usize)> = vec![];
    let mut last = String::new();
    for c in head.chars() {
        match c {
            '(' => path_in.push((core::mem::take(&mut last), 0)),
            ',' => path_in.last_mut()?.1 += 1,
            ')' => {
                path_in.pop()?;
            }
            c if is_word(c) => last.push(c),
            _ => last.clear(),
        }
    }
    if path_in.is_empty() {
        return None;
    }
    // The line becomes a plain case, so the `match` reads whatever was being typed.
    let line_end = src[cursor..].find('\n').map_or(src.len(), |n| cursor + n);
    let cut = format!("{}_ => 0{}", &src[..line_start], &src[line_end..]);
    let (_, info, _) = info(path, &cut)?;
    let (span, _) = info.matches.iter().filter(|(s, _)| s.start <= line_start && line_start < s.end).min_by_key(|(s, _)| s.end - s.start)?;
    let tokens = lex(&cut).0;
    let brace = tokens.iter().find(|t| t.kind == Kind::Sym("{") && t.span.start > span.start)?.span.start;
    let subject_end = tokens.iter().take_while(|t| t.span.end <= brace).last()?.span.end;
    let subject_start = tokens.iter().find(|t| t.span.start >= span.start && t.kind != Kind::Keyword("match"))?.span.start;
    let id = (0..info.spans.len()).filter(|&i| info.spans[i].end == subject_end && info.spans[i].start >= subject_start).min_by_key(|&i| info.spans[i].start)?;
    let mut ty = info.types[id].clone();
    for (name, at) in &path_in {
        let view = types::enum_view(&ty)?;
        let (_, fields) = view.variants().iter().find(|(n, _)| n == name.trim_start_matches('.'))?;
        ty = fields.get(*at)?.1.clone();
    }
    let view = types::enum_view(&ty)?;
    let plain = !matches!(ty, types::Type::Enum(_));
    Some(
        view.variants()
            .iter()
            .map(|(name, fields)| {
                let shown = if plain || dotted { name.clone() } else { format!(".{name}") };
                let names: Vec<&str> = fields.iter().map(|(f, _)| f.as_str()).collect();
                CompletionItem {
                    label: shown.clone(),
                    kind: Some(CompletionItemKind::ENUM_MEMBER),
                    detail: Some(format!("{}.{name}", ty.text())),
                    insert_text: Some(if names.is_empty() { shown } else { format!("{shown}(${{1:{}}})", names.join(", ")) }),
                    insert_text_format: Some(InsertTextFormat::SNIPPET),
                    ..Default::default()
                }
            })
            .collect(),
    )
}

/// In `struct Dog : Animal {`, where a method goes (maybe after `fn`): the methods its interfaces
/// promise that it doesn't write yet, as a heading to fill.
fn promised(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let start = src[..cursor].trim_end_matches(is_word).len();
    let head = src[..start].trim_end();
    let after_fn = head.strip_suffix("fn").filter(|h| !h.ends_with(is_word) && head.len() < start);
    let (before, k) = opened(src, after_fn.map_or(cursor, str::len))?;
    // Back to `struct` on the same heading: `struct Dog<T> : Animal, Display {`.
    let at = (0..k).rev().take_while(|&j| !matches!(before[j].kind, Kind::Sym("{" | "}"))).find(|&j| before[j].kind == Kind::Keyword("struct"))?;
    let name = &src[before.get(at + 1)?.span.start..before[at + 1].span.end];
    let (file, _, _, _) = analyze(path, src);
    let st = file.structs.iter().find(|s| s.name.text == name)?;
    let mut items = vec![];
    for i in st.interfaces.iter().filter_map(|n| file.interfaces.iter().find(|i| i.name.text == n.text)) {
        for (m, _) in i.methods.iter().filter(|(m, _)| !st.methods.iter().any(|x| x.name.text == m.name.text)) {
            // `Self` is this type.
            let self_is = |w: &str| if w.trim_end_matches(|c: char| !is_word(c)) == "Self" { w.replacen("Self", name, 1) } else { w.to_string() };
            let heading: String = types::heading_text(m).split_inclusive(|c: char| !is_word(c)).map(self_is).collect();
            let insert = if after_fn.is_some() { &heading["fn ".len()..] } else { &heading };
            items.push(CompletionItem {
                label: m.name.text.clone(),
                kind: Some(CompletionItemKind::METHOD),
                detail: Some(heading.clone()),
                insert_text: Some(format!("{insert} {{\n\t$0\n}}")),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                ..Default::default()
            });
        }
    }
    Some(items)
}

/// The fields and methods of a value of type `t`. `root`: the length of the edited file, the
/// first in the text: what the other files hide is not offered.
fn members_of(file: &File, t: &Type, root: usize) -> Vec<CompletionItem> {
    let item = |label: &str, kind, detail: String| CompletionItem {
        label: label.into(),
        kind: Some(kind),
        detail: Some(detail),
        ..Default::default()
    };
    let owner = t.owner();
    let hidden = |name: &str| (file.private.iter()).any(|(n, s)| *n == types::method_name(&owner, name) && s.start > root);
    let mut items = vec![];
    // `extend String { fn shout … }`.
    let head = |n: &str| n.split('<').next().unwrap_or("").to_string();
    for s in file.structs.iter().filter(|s| s.extended.is_some() && (s.name.text == owner || (!s.generics.is_empty() && head(&s.name.text) == head(&owner)))) {
        let added = s.methods.iter().filter(|m| m.receiver.is_some() && m.name.text.starts_with(char::is_alphabetic));
        items.extend(added.map(|m| item(&m.name.text, CompletionItemKind::METHOD, types::heading_text(m))));
    }
    if let Type::Struct(d) = t {
        let fields = d.fields().iter().filter(|(n, _)| !hidden(n));
        items.extend(fields.map(|(n, ft)| item(n, CompletionItemKind::FIELD, format!("{n}: {}", ft.text()))));
    }
    if let Type::Tuple(ts) = t {
        items.extend(ts.iter().enumerate().map(|(i, ft)| item(&i.to_string(), CompletionItemKind::FIELD, ft.text())));
    }
    let interface = |name: &str| file.interfaces.iter().find(|i| i.name.text == name);
    let method = |m: &Function| item(&m.name.text, CompletionItemKind::METHOD, types::heading_text(m));
    match t {
        Type::Struct(_) | Type::Enum(_) => {
            if let Some(s) = file.structs.iter().find(|s| s.name.text == owner) {
                // `+` is written `a + b`, never after a dot.
                let own = s.methods.iter().filter(|m| m.receiver.is_some() && !hidden(&m.name.text) && m.name.text.starts_with(char::is_alphabetic));
                items.extend(own.map(method));
                if s.variants.is_none() {
                    items.push(item("to_json", CompletionItemKind::METHOD, "-> String".into()));
                }
                // The default methods of its interfaces it doesn't write itself.
                for i in s.interfaces.iter().filter_map(|n| interface(&n.text)) {
                    let defaults = i.methods.iter().filter(|(m, body)| *body && !s.methods.iter().any(|x| x.name.text == m.name.text));
                    items.extend(defaults.map(|(m, _)| method(m)));
                }
            }
        }
        Type::Any(i) => items.extend(interface(i).into_iter().flat_map(|i| &i.methods).map(|(m, _)| method(m))),
        Type::List(e) => items.extend(list_methods(&e.text())),
        Type::Held(h, e) => {
            let e = e.text();
            let methods: Vec<(&str, String)> = match h {
                types::Held::Channel => vec![("send", format!("(value: {e})")), ("receive", format!("-> {e}?")), ("close", String::new())],
                types::Held::Task => vec![("wait", format!("-> {e}"))],
                types::Held::Shared => vec![("read", format!("-> {e}")), ("change", format!("{{x: var {e} => …}}"))],
            };
            items.extend(methods.into_iter().map(|(m, d)| item(m, CompletionItemKind::METHOD, d)));
        }
        Type::Map(k, v) => {
            let (k, v) = (k.text(), v.text());
            let details = [("length", "-> Int".to_string()), ("contains", format!("(key: {k}) -> Bool")), ("remove", format!("(key: {k}) -> {v}?")), ("keys", format!("-> List<{k}>")), ("values", format!("-> List<{v}>"))];
            items.extend(details.into_iter().map(|(m, d)| item(m, CompletionItemKind::METHOD, d)));
            items.extend(keyed_blocks(&format!("{k}, {v}"), &format!("k: {k}, v: {v}"), &t.text()));
            if k == "String" {
                items.push(item("to_json", CompletionItemKind::METHOD, "-> String".into()));
            }
        }
        Type::Set(e) => {
            let e = e.text();
            let details = [("length", "-> Int".to_string()), ("add", format!("(value: {e})")), ("contains", format!("(value: {e}) -> Bool")), ("remove", format!("(value: {e}) -> Bool"))];
            items.extend(details.into_iter().map(|(m, d)| item(m, CompletionItemKind::METHOD, d)));
            items.extend(keyed_blocks(&e, &format!("x: {e}"), &t.text()));
        }
        _ => {}
    }
    if *t == types::response() {
        items.push(item("header", CompletionItemKind::METHOD, "(name: String) -> String?".into()));
    }
    if *t == types::request() {
        for (name, params) in types::request_methods() {
            let params: Vec<String> = params.iter().map(Type::text).collect();
            let (label, detail, insert) = match name {
                "header(…) is(…)" => ("header", "header(name: String) is(value: String) -> Request".to_string(), "header($1) is($2)".to_string()),
                _ if params.is_empty() => (name, "-> Request".to_string(), name.to_string()),
                _ => (name, format!("({}) -> Request", params.join(", ")), format!("{name}($1)")),
            };
            items.push(CompletionItem { insert_text: Some(insert), insert_text_format: Some(InsertTextFormat::SNIPPET), ..item(label, CompletionItemKind::METHOD, detail) });
        }
        for (name, params, result) in types::request_questions() {
            if params.is_empty() {
                items.push(item(name, CompletionItemKind::METHOD, format!("-> {}", result.text())));
            } else {
                let detail = format!("({}) -> {}", params.iter().map(Type::text).collect::<Vec<_>>().join(", "), result.text());
                items.push(CompletionItem { insert_text: Some(format!("{name}($1)")), insert_text_format: Some(InsertTextFormat::SNIPPET), ..item(name, CompletionItemKind::METHOD, detail) });
            }
        }
    }
    if *t == types::answer() {
        let detail = "header(name: String) is(value: String) -> Answer".to_string();
        items.push(CompletionItem { insert_text: Some("header($1) is($2)".into()), insert_text_format: Some(InsertTextFormat::SNIPPET), ..item("header", CompletionItemKind::METHOD, detail) });
    }
    if matches!(t, Type::Struct(_) | Type::Enum(_) | Type::Optional(_) | Type::Result(..) | Type::Tuple(_) | Type::Any(_) | Type::List(_) | Type::Map(..) | Type::Set(_)) {
        items.push(item("clone", CompletionItemKind::METHOD, t.text()));
    }
    for (receiver, name, result, optional) in types::METHODS {
        if receiver == t {
            let result = if *optional { format!("{}?", result.text()) } else { result.text() };
            items.push(item(name, CompletionItemKind::METHOD, format!("-> {result}")));
        }
    }
    if *t == Type::String {
        for name in types::STRING_METHODS {
            let (params, result) = types::string_method(name).expect("a String method");
            let params: Vec<String> = params.iter().map(Type::text).collect();
            let params = if params.is_empty() { String::new() } else { format!("({})", params.join(", ")) };
            items.push(item(name, CompletionItemKind::METHOD, format!("{params} -> {}", result.text())));
        }
    }
    for name in types::NUMBER_METHODS {
        if let Some((params, result)) = types::number_method(t, name) {
            let params: Vec<String> = params.iter().map(Type::text).collect();
            let params = if params.is_empty() { String::new() } else { format!("({})", params.join(", ")) };
            items.push(item(name, CompletionItemKind::METHOD, format!("{params} -> {}", result.text())));
        }
    }
    items
}

/// The block methods of a Set or a Map, whose block takes `each` as `named`.
fn keyed_blocks(each: &str, named: &str, own: &str) -> Vec<CompletionItem> {
    [("each", format!("{{{each}}}")), ("filter", format!("{{{each} -> Bool}} -> {own}")), ("map", format!("{{{each} -> U}} -> List<U>")), ("any", format!("{{{each} -> Bool}} -> Bool")), ("all", format!("{{{each} -> Bool}} -> Bool"))]
        .into_iter()
        .map(|(name, detail)| (name, detail, format!("{name} {{ {named} => $0 }}")))
        .chain([("fold", format!("(start: A) {{A, {each} -> A}} -> A"), format!("fold(${{1:0}}) {{ acc: ${{2:Int}}, {named} => $0 }}"))])
        .map(|(name, detail, snippet)| CompletionItem {
            insert_text: Some(snippet),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            label: name.into(),
            kind: Some(CompletionItemKind::METHOD),
            detail: Some(detail),
            ..Default::default()
        })
        .collect()
}

/// The methods of a `List<T>` (`elem` = `T`): those taking a block write it, the cursor in its body.
fn list_methods(elem: &str) -> Vec<CompletionItem> {
    let block = |name: &str, detail: String, start: &str| CompletionItem {
        label: name.into(),
        kind: Some(CompletionItemKind::METHOD),
        detail: Some(detail),
        insert_text: Some(format!("{name}{start} {{ x: {elem} => $0 }}")),
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        ..Default::default()
    };
    let plain = |name: &str, detail: String| CompletionItem {
        label: name.into(),
        kind: Some(CompletionItemKind::METHOD),
        detail: Some(detail),
        ..Default::default()
    };
    // `l.map workers(4) { … }`: the number first, then the block's body.
    let workers = |name: &str, detail: String| CompletionItem {
        insert_text: Some(format!("{name} workers(${{1:4}}) {{ x: {elem} => $0 }}")),
        ..block(&format!("{name} workers(…)"), detail, "")
    };
    let mut fold = block("fold", format!("(start: A) {{A, {elem} -> A}} -> A"), "");
    fold.insert_text = Some(format!("fold(${{1:0}}) {{ acc: ${{2:Int}}, x: {elem} => $0 }}"));
    let mut items = vec![
        plain("length", "-> Int".into()),
        plain("add", format!("(x: move {elem})")),
        plain("remove", format!("(index: Int) -> {elem}")),
        block("each", format!("{{{elem}}}"), ""),
        block("filter", format!("{{{elem} -> Bool}} -> List<{elem}>"), ""),
        block("map", format!("{{{elem} -> U}} -> List<U>"), ""),
        workers("each", format!("(n: Int) {{{elem}}}")),
        workers("map", format!("(n: Int) {{{elem} -> U}} -> List<U>")),
        block("any", format!("{{{elem} -> Bool}} -> Bool"), ""),
        block("all", format!("{{{elem} -> Bool}} -> Bool"), ""),
        fold,
        plain("sorted", format!("-> List<{elem}>  ·  sorted {{ a: {elem}, b: {elem} => a < b }}")),
        plain("contains", format!("(x: {elem}) -> Bool")),
        plain("find", format!("(x: {elem}) -> Int?")),
        plain("get", format!("(index: Int) -> {elem}?")),
        plain("take", format!("(n: Int) -> List<{elem}>")),
        plain("skip", format!("(n: Int) -> List<{elem}>")),
        plain("first", format!("-> {elem}?")),
        plain("last", format!("-> {elem}?")),
        plain("is_empty", "-> Bool".into()),
        plain("sum", format!("-> {elem}")),
        plain("min", format!("-> {elem}?")),
        plain("max", format!("-> {elem}?")),
        plain("reversed", format!("-> List<{elem}>")),
        plain("shuffled", format!("-> List<{elem}>")),
        plain("chosen", format!("-> {elem}?")),
        plain("mean", "-> Float?".into()),
        plain("median", "-> Float?".into()),
        plain("to_json", "-> String".into()),
        plain("to_csv", "-> String".into()),
        plain("to_csv separator(…)", "(c: Char) -> String".into()),
    ];
    if elem == "Int" {
        items.extend([plain("deflate", "-> List<Int>".into()), plain("inflate", "-> List<Int>?".into()), plain("inflate at_most(…)", "(size: Int) -> List<Int>?".into()), plain("crc32", "-> Int".into())]);
        items.extend([plain("to_text", "-> String?".into()), plain("to_hex", "-> String".into()), plain("to_base64", "-> String".into()), plain("to_base64url", "-> String".into()), plain("sha256", "-> String".into())]);
    }
    items
}

/// The tokens before the cursor, without the name being typed, and the innermost `{` still open
/// (its place among them). `None` when no new name starts here (after `{`, `,` or a new line).
fn opened(src: &str, cursor: usize) -> Option<(Vec<Token>, usize)> {
    let mut before: Vec<Token> = lex(src).0.into_iter().take_while(|t| t.span.end <= cursor && t.kind != Kind::Eof).collect();
    if before.last().is_some_and(|t| t.span.end == cursor && matches!(t.kind, Kind::Ident | Kind::Type)) {
        before.pop();
    }
    if !matches!(before.last()?.kind, Kind::Sym("{" | ",") | Kind::Newline) {
        return None;
    }
    let mut depth = 0;
    for (k, t) in before.iter().enumerate().rev() {
        match t.kind {
            Kind::Sym("}" | ")" | "]") => depth += 1,
            Kind::Sym("{" | "(" | "[") if depth > 0 => depth -= 1,
            Kind::Sym("{") => return Some((before, k)),
            Kind::Sym("(" | "[") => return None,
            _ => {}
        }
    }
    None
}

/// `Dog { na|`: the fields of `Dog` not written yet. `None` when the cursor is not where a
/// field's name goes.
fn literal_fields(path: &str, src: &str, cursor: usize) -> Option<Vec<CompletionItem>> {
    let (before, k) = opened(src, cursor)?;
    let (mut depth, mut written) = (0, vec![]);
    for j in k + 1..before.len() {
        match before[j].kind {
            Kind::Sym("{" | "(" | "[") => depth += 1,
            Kind::Sym("}" | ")" | "]") => depth -= 1,
            Kind::Sym(":=") if depth == 0 && before[j - 1].kind == Kind::Ident => {
                written.push(&src[before[j - 1].span.start..before[j - 1].span.end]);
            }
            _ => {}
        }
    }
    struct_fields(path, src, &before[..k], &written)
}

/// The fields of the struct named by the last tokens of `before` (`Dog`, `geo.Point`), minus `written`.
fn struct_fields(path: &str, src: &str, before: &[Token], written: &[&str]) -> Option<Vec<CompletionItem>> {
    let text = |k: usize| &src[before[k].span.start..before[k].span.end];
    let k = before.len().checked_sub(1).filter(|&k| before[k].kind == Kind::Type)?;
    let (mut name, mut first) = (text(k).to_string(), k);
    if k >= 2 && before[k - 1].kind == Kind::Sym(".") && before[k - 2].kind == Kind::Ident {
        name = format!("{}.{name}", text(k - 2));
        first = k - 2;
    }
    // `struct Dog {` and `fn make -> Dog {` (or `-> Dog or Fault {`): not a value.
    if first > 0 && matches!(before[first - 1].kind, Kind::Keyword("struct" | "enum" | "or") | Kind::Sym("->")) {
        return None;
    }
    let (file, _, _, _) = analyze(path, src);
    // `geo.Point` → `geometry.Point`.
    if let Some((alias, rest)) = name.split_once('.')
        && let Some(imp) = file.imports.iter().find(|i| i.alias.text == alias)
    {
        name = format!("{}.{rest}", imp.module.text);
    }
    let s = file.structs.iter().find(|s| s.name.text == name && s.variants.is_none())?;
    let hidden = |n: &str| (file.private.iter()).any(|(p, at)| *p == types::method_name(&name, n) && at.start > src.len());
    let fields = s.fields.iter().filter(|f| !written.contains(&f.name.text.as_str()) && !hidden(&f.name.text));
    Some(
        fields
            .map(|f| CompletionItem {
                label: f.name.text.clone(),
                kind: Some(CompletionItemKind::FIELD),
                detail: Some(format!("{}: {}", f.name.text, f.ty_text())),
                insert_text: Some(format!("{} := ", f.name.text)),
                ..Default::default()
            })
            .collect(),
    )
}

// ---- Level 2 completion: variables and functions visible at this place ----

fn tree(src: &str) -> File {
    parser::parse(lex(src).0, src).0
}

/// `fn square(x: Int) -> Int`, and the position of each parameter in this text.
fn heading(f: &Function) -> (String, Vec<[u32; 2]>) {
    let mut text = String::from("fn");
    let mut params = vec![];
    // `fn put(value: Int) at(index: Int)`: each part writes its own parameters.
    for (i, (part, ps)) in f.parts().into_iter().enumerate() {
        text += &format!(" {part}");
        let mut open = false;
        if i == 0 {
            text += &crate::types::generics_text(f);
            // `self` is not an argument at the call (`rex.rename(n)`): it gets no position.
            if let Some(r) = f.receiver {
                text += &format!("({}", r.text());
                open = true;
            }
        }
        for p in ps {
            text += if open { ", " } else { "(" };
            open = true;
            let start = text.encode_utf16().count() as u32;
            text += &format!("{}: {}", p.name.text, p.ty_text());
            params.push([start, text.encode_utf16().count() as u32]);
        }
        if open {
            text += ")";
        }
    }
    if let Some(r) = &f.ret {
        text += &format!(" -> {}", r.text());
    }
    (text, params)
}

fn complete(src: &str, cursor: usize) -> Vec<CompletionItem> {
    let file = tree(src);
    if let Some(h) = &file.header
        && h.open.start < cursor
        && cursor <= h.close.start
    {
        return complete_header(&src[..cursor]);
    }
    let mut items: Vec<CompletionItem> = types::BUILTINS
        .iter()
        .map(|&name| CompletionItem {
            label: name.into(),
            kind: Some(CompletionItemKind::FUNCTION),
            detail: Some(format!("fn {name}(value)")),
            ..Default::default()
        })
        .collect();
    for (name, text) in types::LIBRARY {
        items.push(CompletionItem {
            label: name.to_string(),
            kind: Some(CompletionItemKind::FUNCTION),
            detail: Some(text.to_string()),
            ..Default::default()
        });
    }
    // The other keywords come with the snippets (`let`, `if`, `for`…).
    for word in ["true", "false", "none", "break", "continue", "else"] {
        items.push(CompletionItem { label: word.into(), kind: Some(CompletionItemKind::KEYWORD), ..Default::default() });
    }
    // `import` then types a space, which opens the list of modules and files at once. Typed, not asked:
    // asking for suggestions would bring every snippet and word with them.
    items.push(CompletionItem {
        label: "import".into(),
        kind: Some(CompletionItemKind::KEYWORD),
        command: Some(Command::new(String::new(), "type".into(), Some(vec![serde_json::json!({ "text": " " })]))),
        ..Default::default()
    });
    // Modules: the ones imported (under their alias), then the others, which add their `import`
    // after the last one written.
    let line_of = |at: usize| src[..at.min(src.len())].matches('\n').count() as u32;
    let line = file.imports.iter().map(|i| line_of(i.module.span.end) + 1).max().unwrap_or(0);
    let module = |label: &str| CompletionItem { label: label.into(), kind: Some(CompletionItemKind::MODULE), detail: Some(t!("module_detail")), ..Default::default() };
    for i in &file.imports {
        items.push(module(&i.alias.text));
    }
    for m in types::MODULES.iter().filter(|m| !file.imports.iter().any(|i| i.module.text == **m)) {
        let at = Position::new(line, 0);
        let edit = TextEdit { range: Range::new(at, at), new_text: format!("import {m}\n") };
        items.push(CompletionItem { additional_text_edits: Some(vec![edit]), ..module(m) });
    }
    for f in &file.functions {
        items.push(CompletionItem {
            label: f.name.text.clone(),
            kind: Some(CompletionItemKind::FUNCTION),
            detail: Some(heading(f).0),
            ..Default::default()
        });
    }
    for st in &file.structs {
        let fields: Vec<String> = st.fields.iter().map(|f| format!("{}: {}", f.name.text, f.ty.text())).collect();
        items.push(CompletionItem {
            label: st.name.text.clone(),
            kind: Some(CompletionItemKind::STRUCT),
            detail: Some(format!("struct {} {{ {} }}", written(st), fields.join(", "))),
            ..Default::default()
        });
    }
    for i in file.interfaces.iter().filter(|i| !i.builtin) {
        items.push(CompletionItem { label: i.name.text.clone(), kind: Some(CompletionItemKind::INTERFACE), detail: Some("interface".into()), ..Default::default() });
    }
    let inside = |b: &Block| b.open.start < cursor && cursor <= b.close.start;
    let bodies = file.functions.iter().map(|f| (None, &f.params[..], &f.body));
    let methods = (file.structs.iter())
        .flat_map(|s| s.methods.iter().map(move |m| (m.receiver.map(|_| written(s)), &m.params[..], &m.body)));
    // In a default method, `self` is a `Self`.
    let defaults = (file.interfaces.iter())
        .flat_map(|i| i.methods.iter().map(|(m, _)| (m.receiver.map(|_| "Self".to_string()), &m.params[..], &m.body)));
    let test_bodies = file.tests.iter().map(|t| (None, &[][..], &t.body));
    if let Some((owner, params, body)) = bodies.chain(methods).chain(defaults).chain(test_bodies).find(|(_, _, b)| inside(b)) {
        let mut vars: Vec<(String, String)> = params.iter().map(|p| (p.name.text.clone(), p.ty_text())).collect();
        if let Some(ty) = owner {
            vars.insert(0, ("self".into(), ty));
        }
        visible(body, cursor, &mut vars);
        for (name, ty) in vars {
            items.push(CompletionItem {
                label: name,
                kind: Some(CompletionItemKind::VARIABLE),
                detail: Some(ty),
                ..Default::default()
            });
        }
    }
    items
}

/// Inside the `header`: the keys, or the values of the key after `:=`.
fn complete_header(before: &str) -> Vec<CompletionItem> {
    let line = before.rsplit('\n').next().unwrap_or("");
    if let Some((key, _)) = line.split_once(":=") {
        let Some((_, values, help)) = types::SETTINGS.iter().find(|(k, ..)| *k == key.trim()) else {
            return vec![];
        };
        return values
            .iter()
            .enumerate()
            .map(|(i, v)| CompletionItem {
                label: v.to_string(),
                kind: Some(CompletionItemKind::ENUM_MEMBER),
                detail: Some(if i == 0 { t!("completion_default", help = locale::text(help, &[])) } else { locale::text(help, &[]) }),
                ..Default::default()
            })
            .collect();
    }
    types::SETTINGS
        .iter()
        .map(|(key, values, help)| match values.is_empty() {
            // `name := "…"`: a text, the cursor between its quotes.
            true => CompletionItem {
                label: key.to_string(),
                kind: Some(CompletionItemKind::PROPERTY),
                detail: Some(locale::text(help, &[])),
                insert_text: Some(format!("{key} := \"$1\"")),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                ..Default::default()
            },
            false => CompletionItem {
                label: key.to_string(),
                kind: Some(CompletionItemKind::PROPERTY),
                detail: Some(t!("completion_setting", values = values.join(" | "), help = locale::text(help, &[]))),
                insert_text: Some(format!("{key} := ")),
                ..Default::default()
            },
        })
        .collect()
}

/// `Stack<T>`: a struct's name with its type parameters.
fn written(s: &Struct) -> String {
    let names: Vec<&str> = s.generics.iter().map(|g| g.name.text.as_str()).collect();
    if names.is_empty() { s.name.text.clone() } else { format!("{}<{}>", s.name.text, names.join(", ")) }
}

/// Adds to `vars` the variables of `b` visible at the cursor: declared before it,
/// in this block or in a block containing the cursor.
fn visible(b: &Block, cursor: usize, vars: &mut Vec<(String, String)>) {
    let inside = |b: &Block| b.open.start < cursor && cursor <= b.close.start;
    for s in &b.stmts {
        // `scores.each { x: Int => … }`: inside a block written in this statement.
        let exprs: Vec<&Expr> = match s {
            Stmt::Declare { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => vec![value],
            Stmt::Return { value, .. } => value.iter().collect(),
            Stmt::Check(c) => vec![&c.cond],
            Stmt::If { cond, .. } | Stmt::While { cond, .. } => vec![cond],
            Stmt::Loop { start, end, .. } => vec![start, end],
            Stmt::Each { list, .. } => vec![list],
            Stmt::Match(m) => vec![&m.subject],
            Stmt::Break(_) | Stmt::Continue(_) => vec![],
        };
        for e in exprs {
            in_expr(e, cursor, vars);
        }
        match s {
            // Visible only after its value: in `let x: Int := x + 1`, the 2nd `x` isn't it.
            Stmt::Declare { pattern, ty, value, .. } if value.span.end < cursor => {
                // `let rex := Dog { ... }`: the type is the literal's.
                let written = match (&value.kind, ty) {
                    (ExprKind::StructLit { ty: name, types, .. }, None) if !types.is_empty() => {
                        Some(TypeAst::Generic(name.clone(), types.clone()))
                    }
                    (ExprKind::StructLit { ty: name, .. } | ExprKind::Variant { ty: name, .. }, None) => {
                        Some(TypeAst::Name(name.clone()))
                    }
                    _ => None,
                };
                pattern_names(pattern, ty.as_ref().or(written.as_ref()), vars);
            }
            Stmt::If { then, otherwise, .. } => {
                for b in std::iter::once(then).chain(otherwise).filter(|b| inside(b)) {
                    visible(b, cursor, vars);
                }
            }
            Stmt::While { body, .. } if inside(body) => visible(body, cursor, vars),
            Stmt::Loop { counter, body, .. } if inside(body) => {
                vars.push((counter.text.clone(), "Int".into()));
                visible(body, cursor, vars);
            }
            Stmt::Each { name, value, body, .. } if inside(body) => {
                vars.push((name.text.clone(), String::new()));
                if let Some(v) = value {
                    vars.push((v.text.clone(), String::new()));
                }
                visible(body, cursor, vars);
            }
            Stmt::Match(m) => {
                for arm in m.arms.iter().filter(|a| inside(&a.body)) {
                    if let Some((_, binds)) = arm.case.variant() {
                        binds.into_iter().for_each(|p| pattern_names(p, None, vars));
                    }
                    visible(&arm.body, cursor, vars);
                }
            }
            _ => {}
        }
    }
}

/// The variables visible at the cursor inside `e`: a block's parameters and what it declares,
/// or those of an `if` / `match` giving a value.
fn in_expr(e: &Expr, cursor: usize, vars: &mut Vec<(String, String)>) {
    if !(e.span.start < cursor && cursor <= e.span.end) {
        return;
    }
    let mut each = |es: &mut dyn Iterator<Item = &Expr>| es.for_each(|x| in_expr(x, cursor, vars));
    match &e.kind {
        ExprKind::Block { params, body } => {
            vars.extend(params.iter().map(|p| (p.name.text.clone(), p.ty.text())));
            visible(body, cursor, vars);
        }
        ExprKind::If { cond, then, otherwise } => {
            in_expr(cond, cursor, vars);
            for b in [then, otherwise].into_iter().filter(|b| b.open.start < cursor && cursor <= b.close.start) {
                visible(b, cursor, vars);
            }
        }
        ExprKind::Match(m) => {
            in_expr(&m.subject, cursor, vars);
            for arm in m.arms.iter().filter(|a| a.body.open.start <= cursor && cursor <= a.body.close.end) {
                if let Some((_, binds)) = arm.case.variant() {
                    binds.into_iter().for_each(|p| pattern_names(p, None, vars));
                }
                visible(&arm.body, cursor, vars);
            }
        }
        ExprKind::Call { args, .. } | ExprKind::Static { args, .. } | ExprKind::Variant { args, .. } | ExprKind::Tuple(args) | ExprKind::List(args) | ExprKind::SetLit(args) => {
            each(&mut args.iter())
        }
        ExprKind::Method { receiver, args, .. } => each(&mut std::iter::once(&**receiver).chain(args)),
        ExprKind::Mark(_, x) | ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Try(x) | ExprKind::Outcome { value: x, .. } | ExprKind::Is(x, _) => {
            in_expr(x, cursor, vars)
        }
        ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) | ExprKind::KeyElse(a, b) => each(&mut [&**a, &**b].into_iter()),
        ExprKind::Apply(f, args) => each(&mut std::iter::once(&**f).chain(args)),
        ExprKind::MapLit(pairs) => each(&mut pairs.iter().flat_map(|(k, v)| [k, v])),
        ExprKind::StructLit { fields, base, .. } => each(&mut fields.iter().map(|(_, v)| v).chain(base.as_deref())),
        ExprKind::Else(a, b) => each(&mut [&**a, &**b].into_iter()),
        ExprKind::Interp(parts) => each(&mut parts.iter().filter_map(|p| if let Part::Code(x) = p { Some(x) } else { None })),
        _ => {}
    }
}

/// The names of a pattern with their written type: `let (a, b): (Int, Float)` → `a: Int`, `b: Float`.
fn pattern_names(p: &Pattern, ty: Option<&TypeAst>, vars: &mut Vec<(String, String)>) {
    match (p, ty) {
        (Pattern::Name(n), _) => vars.push((n.text.clone(), ty.map_or(String::new(), TypeAst::text))),
        (Pattern::Ignore(_) | Pattern::Value(_), _) => {}
        (Pattern::Tuple(ps, _), Some(TypeAst::Tuple(ts))) if ps.len() == ts.len() => {
            for (p, t) in ps.iter().zip(ts) {
                pattern_names(p, Some(t), vars);
            }
        }
        (Pattern::Tuple(ps, _), _) => ps.iter().for_each(|p| pattern_names(p, None, vars)),
    }
}

// ---- Parameter help: the `square(x: Int) -> Int` bubble while typing the call ----

fn signature(src: &str, cursor: usize) -> Option<SignatureHelp> {
    // Walk back the tokens from the cursor to the open `(` of the current call,
    // counting the `,`: works even if the line is not finished.
    let tokens = lex(src).0;
    let before: Vec<Token> = tokens.into_iter().take_while(|t| t.span.end <= cursor).collect();
    let (mut depth, mut commas) = (0, 0);
    let mut name = None;
    for (k, t) in before.iter().enumerate().rev() {
        match t.kind {
            Kind::Sym(")") => depth += 1,
            Kind::Sym("(") if depth > 0 => depth -= 1,
            Kind::Sym("(") => {
                // A reserved word too: `files.copy(`, `to(` (parts and names after a dot).
                name = before.get(k.wrapping_sub(1)).filter(|p| matches!(p.kind, Kind::Ident | Kind::Keyword(_))).map(|p| (k - 1, &src[p.span.start..p.span.end]));
                break;
            }
            Kind::Sym(",") if depth == 0 => commas += 1,
            Kind::Sym("{" | "}") | Kind::Newline => return None,
            _ => {}
        }
    }
    let (mut k, name) = name?;
    // `grid.put(3) at(`: the parts already written, each with its arguments.
    let mut parts = vec![name];
    while let Some((previous, args)) = previous_part(&before, k) {
        k = previous;
        parts.insert(0, &src[before[k].span.start..before[k].span.end]);
        commas += args;
    }

    // `web.get(`: the name of Kova's module, whatever alias the file gives it.
    let alias = k.checked_sub(2).filter(|&j| before[j + 1].kind == Kind::Sym(".")).map(|j| &src[before[j].span.start..before[j].span.end]);
    let module = alias.and_then(|a| tree(src).imports.into_iter().find(|i| i.alias.text == a)).map(|i| i.module.text);
    // `files.copy(a) to(`: the message is named by its first part.
    let first = parts[0];
    let in_module = module.map(|m| format!("{m}.{first}"));
    let (label, params) = if types::BUILTINS.contains(&name) {
        let label = format!("fn {name}(value)");
        let start = label.find('(').unwrap() as u32 + 1;
        (label, vec![[start, start + 5]])
    } else if let Some((_, text)) = types::LIBRARY.iter().find(|(n, _)| n.split(' ').next().unwrap_or(n).trim_end_matches("(…)") == in_module.as_deref().unwrap_or(first)) {
        // `fn read_file(path: String) -> …`: the parameter is between the parentheses.
        let (open, close) = (text.find('(').map_or(0, |i| i + 1), text.find(')').unwrap_or(0));
        (text.to_string(), if close > open { vec![[open as u32, close as u32]] } else { vec![] })
    } else {
        let file = tree(src);
        let methods = file.structs.iter().flat_map(|s| &s.methods).chain(file.interfaces.iter().flat_map(|i| i.methods.iter().map(|(m, _)| m)));
        // The function whose parts start with those written: `put` already shows `put(…) at(…)`.
        let starts = |f: &&Function| {
            let names: Vec<&str> = f.parts().into_iter().map(|(n, _)| n).collect();
            names.len() >= parts.len() && names[..parts.len()] == parts[..]
        };
        heading(file.functions.iter().chain(methods).filter(starts).min_by_key(|f| f.breaks.len())?)
    };
    let parameters = params.into_iter().map(|p| ParameterInformation { label: ParameterLabel::LabelOffsets(p), documentation: None });
    Some(SignatureHelp {
        signatures: vec![SignatureInformation {
            label,
            documentation: None,
            parameters: Some(parameters.collect()),
            active_parameter: Some(commas),
        }],
        active_signature: Some(0),
        active_parameter: Some(commas),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(items: &[CompletionItem]) -> Vec<&str> {
        items.iter().filter(|i| i.kind == Some(CompletionItemKind::VARIABLE)).map(|i| i.label.as_str()).collect()
    }

    #[test]
    fn utf16_positions() {
        let src = "fn carré {\n  é😀x\n}";
        let x = src.find('x').unwrap();
        assert_eq!(position(src, x), Position::new(1, 5)); // é = 1 unit, 😀 = 2
        assert_eq!(offset(src, Position::new(1, 5)), x);
        assert_eq!(offset(src, Position::new(1, 99)), src.find("x\n").unwrap() + 1);
    }

    #[test]
    fn completion_of_visible_variables() {
        let src = "fn f(n: Int) {\n  let a: Int := 1\n  if a = 1 {\n    let b: Bool := true\n    HERE\n  }\n  let c: Int := 2\n}\nfn main {}";
        let here = src.find("HERE").unwrap();
        assert_eq!(names(&complete(src, here)), ["n", "a", "b"]);
        // After the `if`: `b` is no longer visible, `c` not yet (we are before it).
        let after_if = src.find("  let c").unwrap();
        assert_eq!(names(&complete(src, after_if)), ["n", "a"]);
        // Functions are always offered.
        assert!(complete(src, here).iter().any(|i| i.label == "main"));
    }

    #[test]
    fn completion_of_modules() {
        // Not imported: offered, and picking it writes the `import` after the ones there.
        let src = "import files\n\nfn main {\n    print(\n}\n";
        let items = complete(src, src.find("print(").unwrap() + 6);
        let sound = items.iter().find(|i| i.label == "sound").expect("sound");
        let edit = &sound.additional_text_edits.as_ref().unwrap()[0];
        assert_eq!((edit.range.start.line, edit.new_text.as_str()), (1, "import sound\n"));
        // Imported: offered once, with no edit.
        let files: Vec<_> = items.iter().filter(|i| i.label == "files").collect();
        assert_eq!(files.len(), 1);
        assert!(files[0].additional_text_edits.is_none());
    }

    #[test]
    fn completion_of_a_bundled_module() {
        let src = "import sound\n\nfn main {\n    sound.\n}\n";
        let items = completion("/tmp/kova-bundled.kova", src, src.find("sound.").unwrap() + 6);
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        for wanted in ["play", "play_bytes", "wav(…) rate(…)", "Error"] {
            assert!(labels.contains(&wanted), "{wanted} in {labels:?}");
        }
        assert!(!labels.contains(&"raw"), "{labels:?}");
    }

    #[test]
    fn completion_with_parentheses() {
        let src = "import sound\n\nfn seven -> Int { return 7 }\n\nfn main {\n    sound.\n}\n";
        let items = completion("/tmp/kova-parens.kova", src, src.find("sound.\n}").unwrap() + 6);
        let text = |label: &str| items.iter().find(|i| i.label == label).and_then(|i| i.insert_text.clone());
        assert_eq!(text("play").as_deref(), Some("play($1)"));
        assert_eq!(text("Error"), None);
        let bare = "fn seven -> Int { return 7 }\n\nfn main {\n    \n}\n";
        let all = completion("/tmp/kova-parens.kova", bare, bare.find("    \n").unwrap() + 4);
        assert_eq!(all.iter().find(|i| i.label == "seven").unwrap().insert_text, None);
        assert_eq!(all.iter().find(|i| i.label == "print").unwrap().insert_text.as_deref(), Some("print($1)"));
    }

    #[test]
    fn completion_inside_a_case() {
        let at = |src: &str| {
            let at = src.find('|').unwrap();
            completion("/tmp/kova-nested.kova", &src.replace('|', ""), at)
        };
        let src = "import sound\n\nfn main {\n    match sound.play(\"x\") {\n        ok => print(\"fini\")\n        err(.|)\n    }\n}\n";
        let items = at(src);
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["NotFound", "NotSound", "NoDevice"]);
        assert_eq!(items[0].insert_text.as_deref(), Some("NotFound(${1:path})"));
        // The case itself, offered with the cursor between the parentheses.
        let cases = at("import sound\n\nfn main {\n    match sound.play(\"x\") {\n        |\n    }\n}\n");
        let err = cases.iter().find(|i| i.label == "err(error)").expect("err");
        assert_eq!(err.insert_text.as_deref(), Some("err(${1:error}) => "));
    }

    #[test]
    fn completion_of_added_methods() {
        let labels = |src: &str| {
            let at = src.find('|').unwrap();
            let items = completion("/tmp/kova-added.kova", &src.replace('|', ""), at);
            items.into_iter().map(|i| i.label).collect::<Vec<_>>()
        };
        let added = "extend String {\n    fn shout(self) -> String := self\n    fn *(self, n: Dog) -> Int := 1\n}\nextend List<Int> {\n    fn total(self) -> Int := 0\n}\nstruct Dog {\n    age: Int\n}\n";
        let text = labels(&format!("{added}fn main {{\n    let s: String := \"a\"\n    s.|\n}}\n"));
        assert!(text.contains(&"shout".to_string()) && !text.contains(&"*".to_string()), "{text:?}");
        let list = labels(&format!("{added}fn main {{\n    let l: List<Int> := [1]\n    l.|\n}}\n"));
        assert!(list.contains(&"total".to_string()), "{list:?}");
        let any = labels("extend List<T> {\n    fn second(self) -> T? := self.get(1)\n}\nfn main {\n    let l: List<Int> := [1]\n    l.|\n}\n");
        assert!(any.contains(&"second".to_string()), "{any:?}");
    }

    #[test]
    fn completion_of_types() {
        let at = |text: &str| {
            let cursor = text.find('|').unwrap();
            completion("/none/main.kova", &text.replace('|', ""), cursor).into_iter().map(|i| i.label).collect::<Vec<_>>()
        };
        let head = "import web\ninterface Pet {\n  fn name(self) -> String\n}\nstruct Box<T> {\n  v: T\n}\nenum Light { Red, Green }\n";
        for place in ["fn f(x: |", "fn f -> |", "fn f -> Int or |", "fn f(x: List<|", "struct Dog : |", "fn f(x: any |"] {
            let found = at(&format!("{head}{place}"));
            for want in ["Int", "String", "List", "Map", "Box", "Light", "Pet", "web.Request"] {
                assert!(found.contains(&want.to_string()), "{place}: {want} missing in {found:?}");
            }
            assert!(!found.contains(&"print".to_string()), "{place}");
        }
        // `let x: | := 1`: text after the cursor changes nothing.
        for text in ["fn main {\n  let x: | := 1\n}\n", "fn main {\n  let x: |\n}\n", "fn main {\n  let x:| := \n}\n", "struct A {\n  n: |\n}\n"] {
            assert!(at(text).contains(&"Int".to_string()), "{text}");
        }
        // An expression is not a type position.
        assert!(!at(&format!("{head}fn f(a: Bool, b: Bool) {{\n  let c: Bool := a or |")).contains(&"List".to_string()));
        assert!(at(&format!("{head}fn main {{\n  let l: Pet := 1\n  |")).contains(&"Pet".to_string()));
    }

    #[test]
    fn completion_of_the_next_parts() {
        let labels = |src: &str| {
            let at = src.find('|').unwrap();
            let src = src.replace('|', "");
            let items = completion("/tmp/kova-parts.kova", &src, at);
            items.into_iter().map(|i| i.label).collect::<Vec<_>>()
        };
        let ui = "import ui\nstruct App {\n    n: Int\n}\nfn view(a: App) -> ui.View {\n    return ui.text(\"x\")\n}\nfn update(a: var App, e: Int) {\n}\nfn main {\n    ui.run(\"T\", App { n := 0 }, view, update) RUN\n}\n";
        assert_eq!(labels(&ui.replace("RUN", "|")), ["width(…)", "height(…)", "frame(…)"]);
        assert_eq!(labels(&ui.replace("RUN", "width(400) he|")), ["height(…)", "frame(…)"]);
        assert_eq!(labels(&ui.replace("RUN", "width(400) height(9) |")), ["frame(…)"]);
        assert_eq!(labels(&ui.replace("RUN", "width(400) height(9) frame(false) |")), Vec::<String>::new());
        let web = "import web\nfn main {\n    web.serve(8080) |\n}\n";
        let offered = labels(web);
        assert!(offered.contains(&"workers(…)".to_string()) && offered.contains(&"log(…)".to_string()), "{offered:?}");
        // A call that has no more parts: nothing.
        assert!(labels("fn main {\n    print(1) |\n}\n").is_empty());
    }

    #[test]
    fn completion_inside_a_block() {
        let src = "fn main {\n  let l: List<Int> := [1]\n  var total: Int := 0\n  l.each { x: Int =>\n    let y: Int := x\n    HERE\n  }\n  let after: Int := 1\n}";
        let here = src.find("HERE").unwrap();
        assert_eq!(names(&complete(src, here)), ["l", "total", "x", "y"]);
        // While its value is typed, a variable is not offered to itself.
        let src = "fn main {\n  let a: Int := 1\n  let n: Int := a\n}";
        assert_eq!(names(&complete(src, src.find(":= a").unwrap() + 4)), ["a"]);
        // After `.` on a List: `filter` writes its block.
        let src = "fn main {\n  let l: List<Int> := [1]\n  l.\n}";
        let items = members("/none/main.kova", src, src.find("l.\n").unwrap() + 2).unwrap();
        let filter = items.iter().find(|i| i.label == "filter").unwrap();
        assert_eq!(filter.insert_text.as_deref(), Some("filter { x: Int => $0 }"));
        assert_eq!(filter.detail.as_deref(), Some("{Int -> Bool} -> List<Int>"));
    }

    #[test]
    fn header_completion() {
        let src = "header {\n    mode := b\n    \n}\nfn main {}";
        let labels = |items: Vec<CompletionItem>| items.into_iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(labels(complete(src, src.find(" b").unwrap() + 2)), ["run", "build"]);
        assert_eq!(labels(complete(src, src.find("    \n").unwrap() + 4)), ["mode", "lock", "lang", "name", "icon"]);
        // `}` not typed yet.
        let src = "header {\n  lock := ";
        assert_eq!(labels(complete(src, src.len())), ["false", "true"]);
    }

    #[test]
    fn completion_in_a_default_method() {
        let src = "interface A {\n  fn s(self) -> Int\n  fn d(self, n: Int) -> Int {\n    HERE\n  }\n}\nfn main {}";
        assert_eq!(names(&complete(src, src.find("HERE").unwrap())), ["self", "n"]);
    }

    #[test]
    fn completion_in_a_test() {
        let src = "test \"sample\" {\n  let a: Int := 1\n  check HERE\n}\nfn main {}";
        assert_eq!(names(&complete(src, src.find("HERE").unwrap())), ["a"]);
    }

    #[test]
    fn completion_while_typing() {
        // `}` not typed yet, statement unfinished: `total` is offered anyway.
        let src = "fn main {\n  var total: Int := 0\n  for i in 1..=3 {\n    total := to";
        assert_eq!(names(&complete(src, src.len())), ["total", "i"]);
    }

    #[test]
    fn match_completion() {
        let src = "enum S { C(r: Float), D }\nfn main {\n  let s := S.D\n  match s {\n    .C(radius) => \n    .D => {}\n  }\n}";
        assert_eq!(names(&complete(src, src.find("=> ").unwrap() + 3)), ["s", "radius"]);
    }

    #[test]
    fn tuple_pattern_completion() {
        let src = "fn main {\n  let (a, (b, _)): (Int, (Float, Bool)) := (1, (2.0, true))\n  HERE\n}";
        let items = complete(src, src.find("HERE").unwrap());
        let vars: Vec<(&str, &str)> = items
            .iter()
            .filter(|i| i.kind == Some(CompletionItemKind::VARIABLE))
            .map(|i| (i.label.as_str(), i.detail.as_deref().unwrap()))
            .collect();
        assert_eq!(vars, [("a", "Int"), ("b", "Float")]);
    }

    fn shown(src: &str, at: &str) -> Option<String> {
        let h = hover("/none/main.kova", src, src.find(at).unwrap())?;
        let HoverContents::Markup(m) = h.contents else { panic!() };
        Some(m.value.trim_start_matches("```kova\n").trim_end_matches("\n```").to_string())
    }

    const DOGS: &str = "struct Dog {\n  name: String\n  age: Int\n  fn bark(self) -> String { return \"woof\" }\n}\nfn main {\n  let rex := Dog { name := \"Rex\", age := 3 }\n  let ages: List<Int> := [1, 2]\n  for a in ages {\n    print(a + rex.age)\n  }\n  print(rex.bark)\n}";

    #[test]
    fn hover_types() {
        assert_eq!(shown(DOGS, "rex :=").as_deref(), Some("rex: Dog"));
        assert_eq!(shown(DOGS, "a + ").as_deref(), Some("a: Int"));
        assert_eq!(shown(DOGS, "+ rex").as_deref(), Some("Int")); // the sum
        assert_eq!(shown(DOGS, "age)").as_deref(), Some("age: Int"));
        assert_eq!(shown(DOGS, "bark)").as_deref(), Some("fn bark(self) -> String"));
        assert_eq!(shown(DOGS, "Dog {").as_deref(), Some("struct Dog"));
        // Still there with an error elsewhere.
        let broken = DOGS.replace("print(rex.bark)", "print(rex.color)");
        assert_eq!(shown(&broken, "rex :=").as_deref(), Some("rex: Dog"));
    }

    #[test]
    fn grey_types() {
        let labels: Vec<String> = hints("/none/main.kova", DOGS)
            .into_iter()
            .map(|h| match h.label {
                InlayHintLabel::String(s) => format!("{}:{s}", h.position.line),
                _ => panic!(),
            })
            .collect();
        assert_eq!(labels, ["8:: Int"]);
    }

    #[test]
    fn one_line_messages() {
        let uri = file_uri("/none/main.kova").unwrap();
        let found = errors(&uri, "fn main {\n    let d := Date.today.plus_days(1)\n}\n");
        assert_eq!(found.len(), 1);
        assert!(!found[0].message.contains('\n') && found[0].message.contains(" — "), "{}", found[0].message);
    }

    #[test]
    fn unused_names() {
        let uri = file_uri("/none/main.kova").unwrap();
        let src = "fn main {\n    let a: Int := 1\n    var b: Int := 2\n    b := 3\n    for i in 0..2 {\n        print(a)\n    }\n    for _ in 0..2 {}\n    let _c: Int := 4\n    for (x, y) in [(1, 2)] {\n        print(x)\n    }\n    var d: Int := 5\n    print(d)\n}\n\nfn spare {}\n";
        let found: Vec<(u32, u32)> = errors(&uri, src).iter().map(|d| (d.range.start.line, d.range.start.character)).collect();
        // `i` and `y`: `b` is written to, `_`, `_c` are meant to be unused; `d` could be a `let`.
        assert_eq!(found, [(4, 8), (9, 12), (12, 8), (16, 3)]);
        // A module alone: its functions are for the files importing it.
        assert!(errors(&uri, "fn spare {}\n").is_empty());
        let imports = errors(&uri, "import files\nimport system\n\nfn main {\n    print(\"{system.args.length}\")\n}\n");
        assert_eq!(imports.iter().map(|d| d.range.start.line).collect::<Vec<_>>(), [0]);
        assert!(errors(&uri, "fn main {\n    let a: Int := \"x\"\n}\n").iter().all(|d| d.severity == Some(DiagnosticSeverity::ERROR)));
    }

    #[test]
    fn definition_in_another_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ok/modules/main.kova");
        let src = std::fs::read_to_string(path).unwrap();
        let uri = file_uri(path).unwrap();
        let place = definition(&uri, &src, src.find("distance(a").unwrap()).unwrap();
        assert!(place.uri.as_str().ends_with("/tests/ok/modules/geometry.kova"));
        let geometry = std::fs::read_to_string(path.replace("main.kova", "geometry.kova")).unwrap();
        let line = geometry.lines().nth(place.range.start.line as usize).unwrap();
        assert!(line.contains("fn distance"), "{line}");
        // A variable: its `let`.
        let place = definition(&uri, &src, src.find("a, o)").unwrap()).unwrap();
        assert_eq!(place.uri, uri);
        assert_eq!(place.range.start, position(&src, src.find("a := geo").unwrap()));
    }

    #[test]
    fn uri_round_trip() {
        let path = "/home/me/my code/é.kova";
        assert_eq!(file_uri(path).unwrap().as_str(), "file:///home/me/my%20code/%C3%A9.kova");
        assert_eq!(file_path(&file_uri(path).unwrap()), path);
        let windows = "c:/Users/me/é.kova";
        assert_eq!(file_uri(windows).unwrap().as_str(), "file:///c%3A/Users/me/%C3%A9.kova");
        assert_eq!(file_path(&file_uri(windows).unwrap()), windows);
    }

    fn labels(items: Option<Vec<CompletionItem>>) -> Vec<String> {
        items.unwrap().into_iter().map(|i| i.label).collect()
    }

    #[test]
    fn extern_functions() {
        let src = "extern c from \"c\" {\n    struct Pair { a: Int32, b: Int32 }\n    fn abs(n: Int32) -> Int32\n    fn len(s: String) -> Int from \"strlen\"\n}\n";
        let items = statics("/none/main.kova", src, "c").unwrap();
        assert_eq!(items.iter().map(|i| i.label.as_str()).collect::<Vec<_>>(), ["Pair", "abs", "len"]);
        assert_eq!(items[1].detail.as_deref(), Some("fn c.abs(n: Int32) -> Int32"));
    }

    #[test]
    fn completion_after_a_dot() {
        let at = |src: &str, cursor: usize| labels(members("/none/main.kova", src, cursor));
        let src = DOGS.replace("print(rex.bark)", "print(rex.ba)");
        assert_eq!(at(&src, src.find("ba)").unwrap() + 2), ["name", "age", "bark", "to_json", "clone"]);
        // Right after the `.`, and on a List.
        let src = DOGS.replace("print(rex.bark)", "ages.");
        assert_eq!(at(&src, src.find("ages.").unwrap() + 5), ["length", "add", "remove", "each", "filter", "map", "each workers(…)", "map workers(…)", "any", "all", "fold", "sorted", "contains", "find", "get", "take", "skip", "first", "last", "is_empty", "sum", "min", "max", "reversed", "shuffled", "chosen", "mean", "median", "to_json", "to_csv", "to_csv separator(…)", "deflate", "inflate", "inflate at_most(…)", "crc32", "to_text", "to_hex", "to_base64", "to_base64url", "sha256", "clone"]);
        let src = "fn main {\n  let s: String := \"a\"\n  print(s.)\n}";
        let found = at(src, src.find(".)").unwrap() + 1);
        assert!(found.contains(&"trim".to_string()) && found.contains(&"to_int".to_string()), "{found:?}");
        // `1.5` being typed; not after a dot.
        let src = "fn main {\n  let x: Float := 1.\n}";
        assert!(at(src, src.find("1.").unwrap() + 2).is_empty());
        assert!(members("/none/main.kova", DOGS, DOGS.find("rex :=").unwrap() + 2).is_none());
    }

    #[test]
    fn completion_of_literal_fields() {
        let at = |src: &str| labels(literal_fields("/none/main.kova", src, src.len()));
        let src = DOGS.replace("{ name := \"Rex\", age := 3 }", "{ name := \"Rex\", ");
        let src = &src[..src.find("Rex\", ").unwrap() + 6];
        assert_eq!(at(src), ["age"]);
        assert_eq!(at(&format!("{src}a")), ["age"]);
        // While typing a value, or a declaration: not fields.
        assert!(literal_fields("/none/main.kova", src, src.find("Rex").unwrap()).is_none());
        assert!(literal_fields("/none/main.kova", "struct Dog {\n  ", 15).is_none());
        let src = "struct Dog {\n  a: Int\n}\nfn make -> Dog {\n  ";
        assert!(literal_fields("/none/main.kova", src, src.len()).is_none());
        // A struct from another file, through its alias.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ok/modules/main.kova");
        let src = "import geometry as geo\nfn main {\n  let p := geo.Point { ";
        assert_eq!(labels(literal_fields(path, src, src.len())), ["x", "y"]);
    }

    const MODULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ok/modules/main.kova");

    #[test]
    fn completion_of_statics_and_modules() {
        let at = |path: &str, src: &str| labels(members(path, src, src.len()));
        let geo = at(MODULES, "import geometry as geo\nfn main {\n  geo.");
        for name in ["distance", "Point", "Animal", "Box"] {
            assert!(geo.contains(&name.to_string()), "{name} in {geo:?}");
        }
        assert!(!geo.iter().any(|n| n == "helper" || n.contains('.')), "{geo:?}");
        let point = at(MODULES, "import geometry as geo\nfn main {\n  geo.Point.");
        assert!(point.contains(&"origin".to_string()) && point.contains(&"from_json".to_string()), "{point:?}");
        // The web server's names.
        assert_eq!(at("/none/main.kova", "import web\nfn main {\n  web.Answer."), ["text", "status", "file", "json"]);
        assert_eq!(at("/none/main.kova", "import web as w\nfn main {\n  w.Log."), ["All", "Start", "Off"]);
        let web = at("/none/main.kova", "import web\nfn main {\n  web.");
        for name in ["get", "post(…) body(…)", "send", "serve", "serve_files(…) at(…)", "Request", "Answer", "WebError"] {
            assert!(web.contains(&name.to_string()), "{name} in {web:?}");
        }
        assert_eq!(web.iter().filter(|n| *n == "serve").count(), 1, "{web:?}");
        assert!(at("/none/main.kova", "import files\nfn main {\n  files.").contains(&"read".to_string()));
        let system = at("/none/main.kova", "import system\nfn main {\n  system.");
        assert!(system.contains(&"run(…) args(…)".to_string()) && system.contains(&"env".to_string()), "{system:?}");
        let src = "import web\nfn main {\n  web.serve(80) { q: web.Request =>\n    print(q.)\n    web.Answer.status(404)\n  }\n}";
        let asked = labels(members("/none/main.kova", src, src.find("q.)").unwrap() + 2));
        for name in ["path", "query", "header", "body"] {
            assert!(asked.contains(&name.to_string()), "{name} in {asked:?}");
        }
        let src = "enum Light { Red, Green }\nfn main {\n  let l := Light.";
        assert_eq!(at("/none/main.kova", src), ["Red", "Green"]);
        let mut dates = members("/none/main.kova", "fn main {\n  let d := Date.", 26).unwrap();
        parts_snippets(&mut dates);
        assert_eq!(dates[0].insert_text.as_deref(), Some("year($1) month($2) day($3)"));
    }

    #[test]
    fn completion_of_imports() {
        let src = "import geometry\nimport ";
        assert_eq!(labels(import_files(MODULES, src, src.len())), ["web", "files", "system", "secure", "log", "ui", "threads", "paths", "url", "arguments", "toml", "xml", "compress", "zip", "net", "websocket", "sqlite", "sound", "ios", "markdown", "shapes"]);
        assert!(import_files(MODULES, "fn main {", 9).is_none());
        assert_eq!(labels(import_files("/nowhere/at/all/main.kova", "import ", 7)), ["web", "files", "system", "secure", "log", "ui", "threads", "paths", "url", "arguments", "toml", "xml", "compress", "zip", "net", "websocket", "sqlite", "sound", "ios", "markdown"]);
        // A folder, then its files.
        let folders = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ok/folders/main.kova");
        assert_eq!(labels(import_files(folders, "import ", 7)), ["web", "files", "system", "secure", "log", "ui", "threads", "paths", "url", "arguments", "toml", "xml", "compress", "zip", "net", "websocket", "sqlite", "sound", "ios", "markdown", "shapes"]);
        assert_eq!(labels(import_files(folders, "import shapes.", 14)), ["circle", "point", "flat"]);
        assert_eq!(labels(import_files(folders, "import shapes.circle\nimport shapes.flat.", 40)), ["square"]);
        // Tab on `import` writes `import` and types the space that opens the list.
        let item = complete("imp", 3).into_iter().find(|i| i.label == "import").unwrap();
        assert_eq!(item.command.map(|c| (c.command, c.arguments)), Some(("type".into(), Some(vec![serde_json::json!({ "text": " " })]))));
    }

    const SHAPES: &str = "enum S { C(radius: Float), D, E }\nfn main {\n    let s := S.D\n    match s {\n        .D => {}\n    }\n}\n";

    #[test]
    fn completion_of_match_cases() {
        let src = SHAPES.replace("D => {}\n", "D => {}\n        C");
        let items = match_cases("/none/main.kova", &src, src.find("        C").unwrap() + 9).unwrap();
        let shown: Vec<(&str, &str)> = items.iter().map(|i| (i.label.as_str(), i.insert_text.as_deref().unwrap())).collect();
        assert_eq!(shown, [(".C(radius)", ".C(${1:radius}) => "), (".E", ".E => ")]);
        // After the dot, which stays.
        let src = SHAPES.replace("D => {}\n", "D => {}\n        .\n");
        let at = src.find("        .\n").unwrap() + 9;
        assert!(starts_case(&src, at));
        assert_eq!(labels(Some(completion("/none/main.kova", &src, at))), ["C(radius)", "E"]);
        // In the body of a case: not a case.
        let src = SHAPES.replace("D => {}", "D => {\n        \n        }");
        assert!(match_cases("/none/main.kova", &src, src.find("{\n        \n").unwrap() + 10).is_none());
    }

    #[test]
    fn type_quick_fix() {
        let uri = file_uri("/none/main.kova").unwrap();
        let src = "fn main {\n    let n := 5\n    print(n)\n}\n";
        let at = Position::new(1, 9);
        let actions = type_fixes(&uri, src, Range::new(at, at));
        let [CodeActionOrCommand::CodeAction(a)] = actions.as_slice() else { panic!("{actions:?}") };
        let edit = &a.edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri][0];
        assert_eq!(edit.new_text, ": Int");
        assert_eq!(edit.range.start, Position::new(1, 9));
        // The cursor at the end of the line, on the value, still offers it; another line does not.
        let end = Position::new(1, 13);
        assert_eq!(type_fixes(&uri, src, Range::new(end, end)).len(), 1);
        let other = Position::new(2, 4);
        assert!(type_fixes(&uri, src, Range::new(other, other)).is_empty());
        // A constant outside any function too.
        let constant = "let LIMIT := 5\nfn main {\n    print(LIMIT)\n}\n";
        let actions = type_fixes(&uri, constant, Range::new(Position::new(0, 6), Position::new(0, 6)));
        let [CodeActionOrCommand::CodeAction(a)] = actions.as_slice() else { panic!("{actions:?}") };
        assert_eq!(a.edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri][0].new_text, ": Int");
    }

    #[test]
    fn warning_quick_fixes() {
        let uri = file_uri("/none/main.kova").unwrap();
        let src = "import files\n\nfn main {\n    var a: Int := 1\n    for i in 0..a {\n        print(1)\n    }\n}\n";
        let fixed = |line: u32| {
            let actions = warning_fixes(&uri, src, Range::new(Position::new(line, 9), Position::new(line, 9)));
            let [CodeActionOrCommand::CodeAction(a)] = actions.as_slice() else { panic!("{actions:?}") };
            let edit = &a.edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri][0];
            let (at, end) = (offset(src, edit.range.start), offset(src, edit.range.end));
            format!("{}{}{}", &src[..at], edit.new_text, &src[end..])
        };
        // Each fix leaves a program that reads, with one warning less.
        for (line, now) in [(0, "fn main {"), (3, "    let a: Int := 1"), (4, "    for _ in 0..a {")] {
            let text = fixed(line);
            assert!(text.contains(now), "{text}");
            let (tree, info, diags, sources) = analyze("/none/main.kova", &text);
            assert!(diags.is_empty());
            assert_eq!(crate::warnings(&info.unwrap(), &tree, &sources).len(), 2, "{text}");
        }
    }

    #[test]
    fn missing_cases_quick_fix() {
        let uri = file_uri("/none/main.kova").unwrap();
        let actions = add_cases(&uri, SHAPES, Range::new(Position::new(3, 10), Position::new(3, 10)));
        let [CodeActionOrCommand::CodeAction(a)] = actions.as_slice() else { panic!("{actions:?}") };
        let edit = &a.edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri][0];
        assert_eq!(edit.new_text, "        .C(radius) => {}\n        .E => {}\n");
        assert_eq!(edit.range.start, Position::new(5, 0));
        // What it writes reads, on an enum and on an optional.
        let fixed = |src: &str, edit: &TextEdit| {
            let at = offset(src, edit.range.start);
            format!("{}{}{}", &src[..at], edit.new_text, &src[at..])
        };
        assert!(analyze("/none/main.kova", &fixed(SHAPES, edit)).2.is_empty());
        let optional = "fn main {\n    let n: Int? := 3\n    match n {\n    }\n}\n";
        let actions = add_cases(&uri, optional, Range::new(Position::new(2, 10), Position::new(2, 10)));
        let [CodeActionOrCommand::CodeAction(a)] = actions.as_slice() else { panic!("{actions:?}") };
        let edit = &a.edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri][0];
        assert_eq!(edit.new_text, "        none => {}\n        value => {}\n");
        let diags = analyze("/none/main.kova", &fixed(optional, edit)).2;
        assert!(diags.is_empty(), "{:?}", diags.iter().map(|d| &d.message).collect::<Vec<_>>());
        // All handled: no light bulb.
        let all = SHAPES.replace("D => {}", "_ => {}");
        assert!(add_cases(&uri, &all, Range::new(Position::new(3, 10), Position::new(3, 10))).is_empty());
    }

    #[test]
    fn completion_of_promised_methods() {
        let src = "interface A {\n  fn same(self, other: Self) -> Bool\n  fn done(self) -> Int { return 1 }\n}\nstruct Dog : A {\n  fn done(self) -> Int { return 2 }\n  ";
        let items = promised("/none/main.kova", src, src.len()).unwrap();
        let shown: Vec<(&str, &str)> = items.iter().map(|i| (i.label.as_str(), i.insert_text.as_deref().unwrap())).collect();
        assert_eq!(shown, [("same", "fn same(self, other: Dog) -> Bool {\n\t$0\n}")]);
        let src = format!("{src}fn sa");
        let items = promised("/none/main.kova", &src, src.len()).unwrap();
        assert_eq!(items[0].insert_text.as_deref(), Some("same(self, other: Dog) -> Bool {\n\t$0\n}"));
    }

    #[test]
    fn renaming() {
        let uri = file_uri("/none/main.kova").unwrap();
        let edits = |src: &str, at: &str, new: &str| {
            let edit = rename(&uri, src, src.find(at).unwrap(), new)?.unwrap();
            let mut ranges: Vec<_> = edit.changes.unwrap()[&uri].iter().map(|e| (e.range.start.line, e.range.start.character)).collect();
            ranges.sort();
            Ok::<_, String>(ranges)
        };
        assert_eq!(edits(DOGS, "rex :=", "max"), Ok(vec![(6, 6), (9, 14), (11, 8)]));
        assert_eq!(edits(DOGS, "age: Int", "years"), Ok(vec![(2, 2), (6, 34), (9, 18)]));
        assert_eq!(edits(DOGS, "Dog {\n", "Hound"), Ok(vec![(0, 7), (6, 13)]));
        // A variant: in its enum, where it is made, and in the `match` cases.
        assert_eq!(edits(SHAPES, "D, E", "Dot"), Ok(vec![(0, 27), (2, 15), (4, 9)]));
        assert!(edits(DOGS, "rex :=", "Max").is_err());
        assert!(edits(DOGS, "rex :=", "while").is_err());
        let uses_self = DOGS.replace("return \"woof\"", "return self.name");
        assert!(edits(&uses_self, "self.name", "me").is_err());
        // A function of another file: renamed there and at the call, `geo.` kept.
        let src = std::fs::read_to_string(MODULES).unwrap();
        let main = file_uri(MODULES).unwrap();
        let edit = rename(&main, &src, src.find("distance(a").unwrap(), "length").unwrap().unwrap();
        let changes = edit.changes.unwrap();
        assert_eq!(changes.len(), 2);
        let call = &changes[&main][0];
        assert_eq!(call.range.start, position(&src, src.find("distance(a").unwrap()));
        assert_eq!(call.range.end, position(&src, src.find("(a, o)").unwrap()));
    }

    #[test]
    fn formatting() {
        let edits = layout("fn main {\nprint( 1 )\n}");
        assert_eq!(edits[0].new_text, "fn main {\n    print(1)\n}\n");
        assert_eq!(edits[0].range.end, Position::new(2, 1));
        assert!(layout("fn main {\n    print(1)\n}\n").is_empty());
    }

    #[test]
    fn test_buttons() {
        let src = "test \"one\" {\n  check 1 = 1\n}\ntest \"two\" {\n}\n";
        let names: Vec<_> = tests(src).iter().map(|t| (t["range"]["start"]["line"].clone(), t["name"].clone())).collect();
        assert_eq!(names, [(serde_json::json!(0), serde_json::json!("one")), (serde_json::json!(3), serde_json::json!("two"))]);
    }

    #[test]
    fn parameter_help() {
        let web = "import web as w\nfn main {\n  w.get(";
        assert!(signature(web, web.len()).unwrap().signatures[0].label.starts_with("fn web.get(url: String)"));
        let src = "fn square(x: Int, y: Bool) -> Int { return x }\nfn main { print(square(1, ";
        let help = signature(src, src.len()).unwrap();
        assert_eq!(help.signatures[0].label, "fn square(x: Int, y: Bool) -> Int");
        assert_eq!(help.active_parameter, Some(1));
        let help = signature(src, src.len() - 4).unwrap(); // right after `square(`
        assert_eq!(help.active_parameter, Some(0));
        let help = signature(src, src.find("square(1").unwrap()).unwrap(); // inside `print(`
        assert_eq!(help.signatures[0].label, "fn print(value)");
    }

    #[test]
    fn keyword_messages() {
        let src = "struct Grid {\n  n: Int\n  fn put(var self, value: Int) at(index: Int) {}\n}\nfn main {\n  var g: Grid := Grid { n := 1 }\n  g.put(1) at(";
        let help = signature(src, src.len()).unwrap();
        assert_eq!(help.signatures[0].label, "fn put(var self, value: Int) at(index: Int)");
        assert_eq!(help.active_parameter, Some(1));
        // A part named by a reserved word.
        let copy = "import files\nfn main {\n  print(files.copy(\"a\") to(";
        let help = signature(copy, copy.len()).unwrap();
        assert_eq!(help.signatures[0].label, "fn files.copy(path: String) to(destination: String) -> Nothing or files.IoError");
        assert_eq!(help.active_parameter, Some(1));
        // While the first part is typed, the bubble already shows the whole message.
        let help = signature(src, src.find("put(1").unwrap() + 4).unwrap();
        assert_eq!(help.active_parameter, Some(0));
        // Hovering `at`, at the call or in the declaration, shows the whole message.
        let src = format!("{src}2)\n}}");
        let shown = |at: usize| match hover("/none/main.kova", &src, at).unwrap().contents {
            HoverContents::Markup(m) => m.value,
            _ => String::new(),
        };
        let heading = "```kova\nfn put(var self, value: Int) at(index: Int)\n```";
        assert_eq!(shown(src.rfind("at(2").unwrap()), heading);
        assert_eq!(shown(src.find("at(index").unwrap() + 1), heading);
        // Offered after `g.` and as a function, the cursor going to each argument.
        let src = "struct Grid {\n  n: Int\n  fn put(var self, value: Int) at(index: Int) {}\n}\nfn between(x: Int) upto(y: Int) {}\nfn main {\n  var g: Grid := Grid { n := 1 }\n  g.\n  \n}";
        let insert = |items: Vec<CompletionItem>, label: &str| items.into_iter().find(|i| i.label == label).and_then(|i| i.insert_text);
        let after_dot = completion("/none/main.kova", src, src.find("g.\n").unwrap() + 2);
        assert_eq!(insert(after_dot, "put(…) at(…)").as_deref(), Some("put($1) at($2)"));
        let blank = completion("/none/main.kova", src, src.rfind("  \n").unwrap() + 2);
        assert_eq!(insert(blank, "between(…) upto(…)").as_deref(), Some("between($1) upto($2)"));
    }
}
