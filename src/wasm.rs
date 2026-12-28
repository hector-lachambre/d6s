//! Browser bindings for the compiler and editor. The site runs these in a dedicated worker.

use std::path::Path;

use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

use crate::language::editor::{self, Position};
use crate::{Diagnostic, Options};

fn diagnostic(d: &Diagnostic) -> Value {
    json!({
        "message": d.message,
        "help": d.help,
        "line": d.span.map(|span| span.line),
        "column": d.span.map(|span| span.column),
        "length": d.span.map(|span| span.length),
    })
}

#[wasm_bindgen]
pub fn render(source: &str, theme: Option<String>, lock: Option<String>) -> String {
    let options = Options { theme, lock };
    match crate::compile_with_theme(source, Path::new(""), &options, true) {
        Ok(crate::Output { drawing, theme, interactive }) => json!({
            "interactive": interactive,
            "theme": if crate::drawing::theme::is_light(&theme.canvas) { "light" } else { "dark" },
            "canvas": theme.canvas,
            "svg": drawing.svg,
            "lock": drawing.lock,
            "warnings": drawing.warnings.iter().map(diagnostic).collect::<Vec<_>>(),
        }),
        Err(error) => json!({ "error": diagnostic(&error) }),
    }
    .to_string()
}

#[wasm_bindgen]
pub fn complete(source: &str, line: usize, column: usize) -> String {
    let at = Position { line: line.max(1), column: column.max(1) };
    let (start, items) = editor::complete(source, at);
    let options: Vec<_> = items
        .iter()
        .map(|item| {
            json!({
                "label": item.label,
                "detail": item.detail,
                "info": item.help,
                "snippet": item.snippet,
            })
        })
        .collect();
    json!({ "start": start, "options": options }).to_string()
}
