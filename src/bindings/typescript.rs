// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use super::{Field, Kind, Shape, Type, UPDATE};
use std::fmt::Write;

/// The enums are left out: wasm-bindgen writes those itself.
pub(super) fn write(types: &[Type]) -> String {
    let mut out = format!(
        "\
// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

// Generated from the Rust types. Do not edit by hand. Run: {UPDATE}
"
    );
    for ty in types {
        match &ty.shape {
            Shape::Choice(_) => {}
            Shape::Struct(fields) => interface(&mut out, &ty.name, None, fields, &ty.doc),
            Shape::Union(variants) => {
                for v in variants {
                    interface(&mut out, &v.class, v.tag.as_ref(), &v.fields, &v.doc);
                }
                out.push('\n');
                comment(&mut out, "", &ty.doc);
                let _ = write!(out, "export type {} =", ty.name);
                for v in variants {
                    let _ = write!(out, "\n    | {}", v.class);
                }
                out.push_str(";\n");
            }
        }
    }
    out
}

fn interface(
    out: &mut String,
    name: &str,
    tag: Option<&String>,
    fields: &[Field],
    doc: &Option<String>,
) {
    out.push('\n');
    comment(out, "", doc);
    let _ = writeln!(out, "export interface {name} {{");
    if let Some(tag) = tag {
        let _ = writeln!(out, "    type: '{tag}';");
    }
    for field in fields {
        comment(out, "    ", &field.doc);
        let name = camel_case(&field.name);
        // What is not there comes back as undefined, and null is taken too.
        let _ = match (field.required, &field.kind) {
            (true, kind) => writeln!(out, "    {name}: {};", hint(kind)),
            (false, Kind::Optional(kind)) => {
                writeln!(out, "    {name}?: {} | null | undefined;", hint(kind))
            }
            (false, kind) => writeln!(out, "    {name}?: {};", hint(kind)),
        };
    }
    out.push_str("}\n");
}

fn comment(out: &mut String, indent: &str, doc: &Option<String>) {
    let Some(doc) = doc else { return };
    if !doc.contains('\n') {
        let _ = writeln!(out, "{indent}/** {doc} */");
        return;
    }
    let _ = writeln!(out, "{indent}/**");
    for line in doc.lines() {
        let _ = writeln!(out, "{}", format!("{indent} * {line}").trim_end());
    }
    let _ = writeln!(out, "{indent} */");
}

fn hint(kind: &Kind) -> String {
    match kind {
        Kind::Str => "string".into(),
        Kind::Int | Kind::Float => "number".into(),
        Kind::Bool => "boolean".into(),
        Kind::Bytes => "Uint8Array".into(),
        Kind::Null => "null | undefined".into(),
        Kind::Optional(inner) => format!("{} | undefined", hint(inner)),
        Kind::List(inner) => match hint(inner) {
            inner if inner.contains(' ') => format!("({inner})[]"),
            inner => format!("{inner}[]"),
        },
        Kind::Named(name) => name.clone(),
    }
}

/// The wasm binding names its keys the way JavaScript does.
fn camel_case(name: &str) -> String {
    let mut words = name.split('_');
    let first = words.next().unwrap_or_default().to_string();
    words.fold(first, |mut name, word| {
        let mut letters = word.chars();
        name.extend(letters.next().map(|c| c.to_ascii_uppercase()));
        name.push_str(letters.as_str());
        name
    })
}
