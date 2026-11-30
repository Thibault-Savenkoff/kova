//! A small world in memory for the interpreter in the browser (the course): files and folders that a
//! lesson makes up, and the lines a keyboard would give. A browser has neither, so without this a
//! program reading a file could only fail. On a computer `ON` is false and none of this is used.
//!
//! Paths are written as the program writes them (`notes.txt`, `data/a.csv`), `.` and `..` understood.
//! There is no current folder to leave: `/` and `\` count as the same separator.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The world exists only where the system has no files: the browser.
pub const ON: bool = cfg!(target_arch = "wasm32");

#[derive(Default)]
struct World {
    files: BTreeMap<String, Vec<u8>>,
    folders: BTreeSet<String>,
    input: VecDeque<Vec<u8>>,
}

thread_local! {
    static WORLD: RefCell<World> = RefCell::new(World::default());
}

/// Fills the world: the files that exist, and the text the keyboard gives (a line at a time).
#[allow(dead_code)] // the browser fills the world; a computer has the real files
pub fn set(files: Vec<(String, Vec<u8>)>, input: &str) {
    WORLD.with(|w| {
        let mut w = w.borrow_mut();
        *w = World::default();
        for (path, bytes) in files {
            let path = clean(&path);
            let mut at = 0;
            while let Some(i) = path[at..].find('/') {
                w.folders.insert(path[..at + i].to_string());
                at += i + 1;
            }
            w.files.insert(path, bytes);
        }
        w.input = input.split_inclusive('\n').map(|l| l.as_bytes().to_vec()).collect();
    });
}

/// `a/./b//c/../d` is `a/b/d`.
fn clean(path: &str) -> String {
    let mut parts: Vec<&str> = vec![];
    for p in path.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

fn is_folder(w: &World, path: &str) -> bool {
    let prefix = format!("{path}/");
    path.is_empty() || w.folders.contains(path) || w.files.keys().any(|f| f.starts_with(&prefix))
}

/// Why an operation failed, as the codes `files.IoError` has behind it: 1 not found, 3 a folder where a
/// file was meant, 5 anything else.
pub const NOT_FOUND: i64 = 1;
pub const IS_FOLDER: i64 = 3;
pub const OTHER: i64 = 5;

pub fn read(path: &str) -> Result<Vec<u8>, i64> {
    let path = clean(path);
    WORLD.with(|w| {
        let w = w.borrow();
        match w.files.get(&path) {
            Some(b) => Ok(b.clone()),
            None if is_folder(&w, &path) => Err(IS_FOLDER),
            None => Err(NOT_FOUND),
        }
    })
}

pub fn write(path: &str, bytes: &[u8], append: bool) -> Result<(), i64> {
    let path = clean(path);
    WORLD.with(|w| {
        let mut w = w.borrow_mut();
        if path.is_empty() || is_folder(&w, &path) {
            return Err(IS_FOLDER);
        }
        if !is_folder(&w, parent(&path)) {
            return Err(NOT_FOUND);
        }
        let file = w.files.entry(path).or_default();
        if !append {
            file.clear();
        }
        file.extend_from_slice(bytes);
        Ok(())
    })
}

pub fn exists(path: &str) -> bool {
    let path = clean(path);
    WORLD.with(|w| {
        let w = w.borrow();
        w.files.contains_key(&path) || is_folder(&w, &path)
    })
}

pub fn is_dir(path: &str) -> bool {
    let path = clean(path);
    WORLD.with(|w| is_folder(&w.borrow(), &path))
}

pub fn size(path: &str) -> Result<u64, i64> {
    read(path).map(|b| b.len() as u64)
}

/// The names in a folder, sorted.
pub fn list(path: &str) -> Result<Vec<String>, i64> {
    let path = clean(path);
    WORLD.with(|w| {
        let w = w.borrow();
        if w.files.contains_key(&path) {
            return Err(OTHER);
        }
        if !is_folder(&w, &path) {
            return Err(NOT_FOUND);
        }
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        let mut names = BTreeSet::new();
        for name in w.files.keys().chain(w.folders.iter()) {
            if let Some(rest) = name.strip_prefix(&prefix) {
                if !rest.is_empty() {
                    names.insert(rest.split('/').next().unwrap_or("").to_string());
                }
            }
        }
        Ok(names.into_iter().collect())
    })
}

pub fn make_folder(path: &str) -> Result<(), i64> {
    let path = clean(path);
    WORLD.with(|w| {
        let mut w = w.borrow_mut();
        if w.files.contains_key(&path) {
            return Err(OTHER);
        }
        let mut at = 0;
        while let Some(i) = path[at..].find('/') {
            w.folders.insert(path[..at + i].to_string());
            at += i + 1;
        }
        if !path.is_empty() {
            w.folders.insert(path);
        }
        Ok(())
    })
}

pub fn remove(path: &str) -> Result<(), i64> {
    let path = clean(path);
    WORLD.with(|w| {
        let mut w = w.borrow_mut();
        if w.files.remove(&path).is_some() {
            Ok(())
        } else if is_folder(&w, &path) {
            Err(IS_FOLDER)
        } else {
            Err(NOT_FOUND)
        }
    })
}

/// The next line of the keyboard, without its end of line; `None` when there is no more.
pub fn line() -> Option<Vec<u8>> {
    WORLD.with(|w| {
        let mut line = w.borrow_mut().input.pop_front()?;
        for end in *b"\n\r" {
            if line.last() == Some(&end) {
                line.pop();
            }
        }
        Some(line)
    })
}
