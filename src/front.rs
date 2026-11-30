//! Reading a program: its file and the files it imports, then the checks (syntax, types, ownership).
//! Shared by `kova` and by the in-browser playground (`playground/`).
use crate::locale::t;
use crate::{ast, diag, lexer, locale, ownership, packages, parser, types, ui};

pub fn analyze(path: &str, source: &str) -> (ast::File, Option<types::Info>, Vec<diag::Diag>, diag::Sources) {
    let read = || load(path, source);
    let (mut file, mut nb_exprs, mut diags, mut sources) = read();
    let lang = file.header.iter().flat_map(|h| &h.settings).find(|(k, _)| k.text == "lang").map(|(_, v)| v.text.as_str());
    if locale::choose(lang) {
        // The messages were written in the other language: read again.
        (file, nb_exprs, diags, sources) = read();
    }
    let source = sources.text.as_str();
    // Syntax errors: stop here, otherwise the type checker would invent more of them
    // (a variable whose `let` is unreadable would be "unknown" everywhere).
    if diags.is_empty() {
        let (mut info, d) = types::check(&file, nb_exprs, source);
        // Ownership only on a well-typed program: it relies on the types.
        diags = if d.is_empty() { ownership::check(&file, &mut info, source) } else { d };
        diags.sort_by_key(|d| d.span.start);
        // A `_ =>` read twice (`Parser::nest`) would say its errors twice.
        diags.dedup_by(|a, b| a.span == b.span && a.message == b.message);
        return (file, Some(info), diags, sources);
    }
    diags.sort_by_key(|d| d.span.start);
    (file, None, diags, sources)
}

/// Reads the file `path` (its text: `source`) and the files it imports, one after the other in
/// one text (`diag::Sources`), into a single tree: the imported files' names come qualified
/// (`geometry.Point`). Their `main`, `test`s and `header` are not used (PLAN 2.9).
/// The folder `import shapes.circle` starts from: the file's own, or the nearest folder above it
/// where every file it imports exists (`shapes/circle.kova` opened alone, importing `shapes.point`).
pub fn program_folder(path: &str, imports: &[ast::Import]) -> std::path::PathBuf {
    let own = std::path::Path::new(path).parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let files: Vec<String> = (imports.iter().filter(|i| i.package.is_none()).map(|i| &i.module.text))
        .filter(|m| !types::MODULES.contains(&m.as_str()))
        .map(|m| format!("{}.kova", m.replace('.', std::path::MAIN_SEPARATOR_STR)))
        .collect();
    let finds = |d: &std::path::Path| files.iter().all(|f| d.join(f).is_file());
    if files.is_empty() || finds(&own) {
        return own;
    }
    let here = if own.as_os_str().is_empty() { std::path::Path::new(".") } else { &own };
    let above = here.canonicalize().ok().and_then(|o| o.ancestors().skip(1).find(|d| finds(d)).map(|d| d.to_path_buf()));
    above.unwrap_or(own)
}

/// The text of an imported file: the real one, or in the browser one the lesson made up (`vfs.rs`).
fn read_text(path: &std::path::Path) -> Option<String> {
    if crate::vfs::ON {
        return crate::vfs::read(&path.to_string_lossy()).ok().and_then(|b| String::from_utf8(b).ok());
    }
    std::fs::read_to_string(path).ok()
}

pub fn load(path: &str, source: &str) -> (ast::File, usize, Vec<diag::Diag>, diag::Sources) {
    let mut sources = diag::Sources::new();
    sources.add(path, source);
    let (tokens, mut diags) = lexer::lex(source);
    let (mut root, mut ids, d) = parser::parse(tokens, source);
    // A text or a comment never closed swallows the rest of the file: what the parser then
    // complains about after that point is a consequence, not a second mistake.
    let cut = diags.iter().map(|d| d.span.start).min();
    diags.extend(d.into_iter().filter(|d| cut.is_none_or(|c| d.span.start <= c)));
    if let Some(Err(d)) = crate::icon(path, &root) {
        diags.push(d);
    }
    let dir = program_folder(path, &root.imports);
    let stem = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut loaded: Vec<ast::File> = vec![];
    let mut done = std::collections::HashSet::new();
    // Depth first: `chain` = the files being read, to refuse a cycle.
    fn visit(
        imports: &[ast::Import],
        origin: Option<diag::Span>,
        chain: &mut Vec<String>,
        done: &mut std::collections::HashSet<String>,
        dir: &std::path::Path,
        // Where `kova.lock` is: the root program's folder.
        root_dir: &std::path::Path,
        sources: &mut diag::Sources,
        ids: &mut usize,
        diags: &mut Vec<diag::Diag>,
        loaded: &mut Vec<ast::File>,
        // A package's name → (address, version, its folder).
        packs: &mut std::collections::HashMap<String, (String, String, std::path::PathBuf)>,
    ) {
        let mut aliases: std::collections::HashMap<&str, diag::Span> = std::collections::HashMap::new();
        for imp in imports {
            let m = &imp.module.text;
            if let Some(first) = aliases.insert(&imp.alias.text, imp.alias.span) {
                let (line, _) = diag::line_col(&sources.text, first.start);
                diags.push(diag::Diag::new(imp.alias.span, t!("import_twice", name = imp.alias.text, line = line)));
                continue;
            }
            // `import web`: Kova's own module, even from a file named `web.kova`.
            let bundled = types::bundled(m);
            if (types::MODULES.contains(&m.as_str()) && bundled.is_none()) || chain.last() == Some(m) && bundled.is_some() {
                continue;
            }
            if bundled.is_some() {
            } else if let Some((address, version)) = &imp.package {
                match packs.get(m) {
                    Some((a, v, _)) if (a, v) == (&address.text, &version.text) => continue,
                    Some((a, v, _)) => {
                        let msg = t!("package_two_versions", name = m, first = format!("{a} {v}"), second = format!("{} {}", address.text, version.text));
                        diags.push(diag::Diag::new(address.span, msg));
                        continue;
                    }
                    None if done.contains(m) => {
                        diags.push(diag::Diag::new(address.span, t!("package_name_taken", name = m)));
                        continue;
                    }
                    None => {}
                }
                let download = packages::DOWNLOAD.load(std::sync::atomic::Ordering::Relaxed);
                match packages::locate(&address.text, &version.text, root_dir, download) {
                    Ok(d) => {
                        packs.insert(m.clone(), (address.text.clone(), version.text.clone(), d));
                    }
                    Err(msg) => {
                        diags.push(diag::Diag::new(address.span, msg));
                        continue;
                    }
                }
            } else if packs.contains_key(m) {
                diags.push(diag::Diag::new(imp.module.span, t!("package_name_taken", name = m)));
                continue;
            }
            if chain.contains(m) {
                let cycle = [&chain[chain.iter().position(|c| c == m).unwrap()..], std::slice::from_ref(m)].concat();
                diags.push(diag::Diag::new(imp.module.span, t!("import_cycle", cycle = cycle.join(" → "))));
                continue;
            }
            if !done.insert(m.clone()) {
                continue;
            }
            // Written with the separator the importing file's path uses (`/`, or Windows' `\`),
            // so that run and build show the same path everywhere.
            // A package's files are in its folder: `kova_json` = `package.kova`, `kova_json.util` =
            // `util.kova` there.
            let (first, rest) = m.split_once('.').unwrap_or((m, ""));
            let pack = packs.get(first).map(|(.., d)| d.clone());
            let here = pack.as_deref().unwrap_or(dir);
            let dir_text = here.to_string_lossy();
            let sep = dir_text.chars().rev().find(|c| matches!(c, '/' | '\\')).unwrap_or('/');
            // `shapes.circle` = `shapes/circle.kova`, from the program's folder.
            let path = match &pack {
                Some(_) if rest.is_empty() => packages::ENTRY.trim_end_matches(".kova").to_string(),
                Some(_) => rest.replace('.', &sep.to_string()),
                None => m.replace('.', &sep.to_string()),
            };
            let shown = if dir_text.is_empty() { format!("{path}.kova") } else { format!("{dir_text}{sep}{path}.kova") };
            let file = std::path::PathBuf::from(&shown);
            let Some(text) = bundled.map(String::from).or_else(|| read_text(&file)) else {
                let mut names: Vec<&str> = crate::types::MODULES.to_vec();
                names.sort();
                let help = t!("import_not_found_help", name = m, modules = names.join(", "));
                diags.push(diag::Diag::new(imp.module.span, t!("import_not_found", file = shown)).help(help));
                continue;
            };
            let shown = if bundled.is_some() { format!("{m}.kova") } else { shown };
            let base = sources.add(&shown, &text);
            let origin = origin.unwrap_or(imp.module.span);
            *sources.origins.last_mut().unwrap() = Some(origin);
            let (mut tokens, d) = lexer::lex(&text);
            let shift = |s: diag::Span| diag::Span::new(s.start + base, s.end + base);
            tokens.iter_mut().for_each(|t| t.span = shift(t.span));
            diags.extend(d.into_iter().map(|d| diag::Diag { span: shift(d.span), ..d }));
            let package = pack.is_some().then_some(first);
            let (tree, next, d) = parser::parse_in(tokens, &sources.text, *ids, Some(m), package);
            *ids = next;
            diags.extend(d);
            for l in &tree.langs {
                diags.push(diag::Diag::new(l.name.span, t!("import_lang_later")));
            }
            chain.push(m.clone());
            visit(&tree.imports, Some(origin), chain, done, dir, root_dir, sources, ids, diags, loaded, packs);
            chain.pop();
            loaded.push(tree);
        }
    }
    let mut chain = vec![stem];
    let imports = std::mem::take(&mut root.imports);
    let root_dir = std::path::Path::new(path).parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let mut packs = std::collections::HashMap::new();
    // The numbers' methods written in Kova (`src/library/numbers.kova`) are always there.
    let mut visited = imports.clone();
    // (Not for a translation file: it holds `lang` blocks and nothing else.)
    let translation = !root.langs.is_empty() && root.functions.is_empty();
    if !translation && !imports.iter().any(|i| i.module.text == "numbers") {
        let name = ast::Name { text: "numbers".to_string(), span: diag::Span::new(0, 0) };
        visited.push(ast::Import { module: name.clone(), alias: name, package: None });
    }
    visit(&visited, None, &mut chain, &mut done, &dir, &root_dir, &mut sources, &mut ids, &mut diags, &mut loaded, &mut packs);
    root.imports = imports;
    // With the file each one is read from, as messages name it: a package's under its address.
    root.modules = (done.into_iter())
        .map(|m| {
            let (first, rest) = m.split_once('.').unwrap_or((&m, ""));
            let file = match packs.get(first) {
                Some((address, ..)) if rest.is_empty() => format!("{address}/{}", packages::ENTRY),
                Some((address, ..)) => format!("{address}/{}.kova", rest.replace('.', "/")),
                None => format!("{}.kova", m.replace('.', "/")),
            };
            (m, file)
        })
        .collect();
    // `import ui`: its module, made for this program (src/ui.rs).
    let files: Vec<&ast::File> = std::iter::once(&root).chain(&loaded).collect();
    // After a syntax error, nothing is checked further: the module would only add errors.
    match ui::module(&files).filter(|_| diags.is_empty()) {
        Some(Ok(text)) => {
            let base = sources.add("ui", &text);
            root.ui_from = Some(base);
            let (mut tokens, d) = lexer::lex(&text);
            tokens.iter_mut().for_each(|t| t.span = diag::Span::new(t.span.start + base, t.span.end + base));
            diags.extend(d);
            let (tree, next, d) = parser::parse_in(tokens, &sources.text, ids, Some("ui"), None);
            ids = next;
            diags.extend(d);
            loaded.push(tree);
        }
        Some(Err(d)) => diags.extend(d),
        None => {}
    }
    for m in loaded {
        root.functions.extend(m.functions);
        root.structs.extend(m.structs);
        root.interfaces.extend(m.interfaces);
        root.private.extend(m.private);
        root.externs.extend(m.externs);
        root.ui_runs.extend(m.ui_runs);
    }
    root.join_extensions();
    (root, ids, diags, sources)
}
