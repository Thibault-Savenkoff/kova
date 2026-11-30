//! Kova in the browser: the front end and the interpreter of the compiler, as one WebAssembly module.
//! `kova_run(source)` returns the program's output (or its errors) as text.
#![allow(dead_code, unused_imports, unused_variables)]
#[path = "../../src/ast.rs"] mod ast;
#[path = "../../src/bigint.rs"] mod bigint;
#[path = "../../src/crypto.rs"] mod crypto;
#[path = "../../src/csv.rs"] mod csv;
#[path = "../../src/deflate.rs"] mod deflate;
#[path = "../../src/diag.rs"] mod diag;
#[path = "../../src/http.rs"] mod http;
#[path = "../../src/inline.rs"] mod inline;
#[path = "../../src/interp.rs"] mod interp;
#[path = "../../src/json.rs"] mod json;
#[path = "../../src/kir.rs"] mod kir;
#[path = "../../src/lexer.rs"] mod lexer;
#[path = "../../src/locale.rs"] mod locale;
#[path = "../../src/ownership.rs"] mod ownership;
#[path = "../../src/packages.rs"] mod packages;
#[path = "../../src/parser.rs"] mod parser;
#[path = "../../src/regex.rs"] mod regex;
#[path = "../../src/shared.rs"] mod shared;
#[path = "../../src/types.rs"] mod types;
#[path = "../../src/ui.rs"] mod ui;
#[path = "../../src/vfs.rs"] mod vfs;
mod web;
#[path = "../../src/front.rs"] mod front;
mod codegen { pub const SYSTEMS: [&str; 5] = ["linux", "mac", "windows", "android", "ios"]; }
mod icon { #[derive(Clone)] pub struct Icon; }
extern crate alloc;
#[path = "../../src/debug.rs"] mod debug;
#[path = "../../src/format.rs"] mod format;
pub use front::analyze;

/// The icon is only for built programs.
fn icon(_path: &str, _tree: &ast::File) -> Option<Result<icon::Icon, diag::Diag>> {
    None
}

use serde_json::json;

/// Runs (or only checks) one program; the answer is a JSON text.
fn evaluate(source: &str, french: bool, run: bool) -> String {
    // Without a `header { lang }`, the language comes from the environment: this one is ours.
    locale::FORCED.store(locale::recognize(if french { "fr" } else { "en" }).unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    locale::choose(None);
    let (tree, info, diags, sources) = analyze("main.kova", source);
    let mut list = vec![];
    for d in &diags {
        let k = sources.file_of(d.span.start);
        let (line, col) = if k == 0 { diag::line_col(source, d.span.start) } else { (0, 0) };
        let (end_line, end_col) = if k == 0 { diag::line_col(source, d.span.end) } else { (0, 0) };
        list.push(json!({ "line": line, "col": col, "endLine": end_line, "endCol": end_col, "message": d.message, "help": d.help, "text": diag::render(d, &sources) }));
    }
    let Some(info) = info.filter(|_| diags.is_empty()) else {
        return json!({ "ok": false, "out": "", "err": diags.iter().map(|d| diag::render(d, &sources)).collect::<Vec<_>>().join("\n"), "diags": list }).to_string();
    };
    if !tree.functions.iter().any(|f| f.name.text == "main") {
        let d = diag::Diag::new(diag::Span::new(0, 0), t!("main_missing"));
        return json!({ "ok": false, "out": "", "err": diag::render(&d, &sources), "diags": [] }).to_string();
    }
    if !run {
        return json!({ "ok": true, "out": "", "err": "", "diags": [] }).to_string();
    }
    if !tree.externs.is_empty() || tree.ui_from.is_some() || info.threads {
        let said = if french {
            "Cette partie de Kova (fenêtres, threads, extern) a besoin d'un vrai ordinateur : installe Kova pour l'essayer."
        } else {
            "This part of Kova (windows, threads, extern) needs a real computer: install Kova to try it."
        };
        return json!({ "ok": false, "out": "", "err": said, "diags": [] }).to_string();
    }
    let program = kir::translate(&tree, &info, &sources.text, true, false, false, false);
    let files: Vec<String> = sources.files.iter().map(|(path, _)| path.clone()).collect();
    let mut out = Capped(vec![], false);
    // The browser gives a worker about 1 MB of stack unless the module asks for more (see build.sh).
    let (code, message) = interp::run_into(&program, &files, &[], &mut out, 48 << 20);
    json!({ "ok": code == 0, "code": code, "out": String::from_utf8_lossy(&out.0), "cut": out.1, "err": message, "diags": [] }).to_string()
}

/// The output of a program, kept up to 200 KB (a loop printing forever must not fill the page).
struct Capped(Vec<u8>, bool);

impl std::io::Write for Capped {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let room = (200_000usize).saturating_sub(self.0.len());
        self.1 |= bytes.len() > room;
        self.0.extend_from_slice(&bytes[..bytes.len().min(room)]);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// The JavaScript side talks to the module through memory: it asks for room (`kova_alloc`), writes
// the program there, calls `kova_eval`, and reads the answer (a length, then the bytes).
/// The answer: its length (4 bytes), then its text, in a box the page frees with `kova_free`.
fn answered(answer: String) -> *const u8 {
    let mut bytes = (answer.len() as u32).to_le_bytes().to_vec();
    bytes.extend_from_slice(answer.as_bytes());
    Box::into_raw(bytes.into_boxed_slice()) as *const u8
}

#[unsafe(no_mangle)]
pub extern "C" fn kova_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

#[unsafe(no_mangle)]
pub extern "C" fn kova_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

#[unsafe(no_mangle)]
pub extern "C" fn kova_eval(ptr: *mut u8, len: usize, french: u32, run: u32) -> *const u8 {
    let source = unsafe { String::from_raw_parts(ptr, len, len) };
    let answer = evaluate(&source, french != 0, run != 0);
    answered(answer)
}

/// The world the next programs see: `{"files": {"name": "text"}, "input": "lines…"}` (see `vfs.rs`).
#[unsafe(no_mangle)]
pub extern "C" fn kova_world(ptr: *mut u8, len: usize) {
    let text = unsafe { String::from_raw_parts(ptr, len, len) };
    let world: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let files = world["files"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").as_bytes().to_vec())).collect()).unwrap_or_default();
    vfs::set(files, world["input"].as_str().unwrap_or(""));
}

#[unsafe(no_mangle)]
pub extern "C" fn kova_format(ptr: *mut u8, len: usize) -> *const u8 {
    let source = unsafe { String::from_raw_parts(ptr, len, len) };
    let answer = format::format(&source).unwrap_or(source);
    answered(answer)
}
use locale::t;
