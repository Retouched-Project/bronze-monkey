// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use crate::types::coded::upper_snake;

use super::{Field, Kind, Shape, Type, UPDATE, Variant};
use std::fmt::Write;

const MARKER: &str = "# Everything below is generated from the Rust types. Do not edit by hand.";

/// The functions and classes above the marker are written by hand and stay.
pub(super) fn write(stub: &str, types: &[Type]) -> String {
    let by_hand = stub.split(MARKER).next().unwrap_or_default();
    let mut out = format!("{by_hand}{MARKER}\n# Run: {UPDATE}\n");
    for ty in types {
        match &ty.shape {
            Shape::Choice(members) => {
                let _ = write!(out, "\nclass {}(IntEnum):\n", ty.name);
                docstring(&mut out, &ty.doc);
                for (name, code) in members {
                    let _ = writeln!(out, "    {} = {code}", upper_snake(name));
                }
                if ty.name == "ErrorCode" {
                    out.push('\n');
                    for (name, _) in members {
                        let _ = writeln!(out, "class {name}Error(Error): ...");
                    }
                }
            }
            Shape::Struct(fields) => class(&mut out, types, &ty.name, None, fields, &ty.doc),
            Shape::Union(variants) => union(&mut out, types, ty, variants),
        }
    }
    out
}

fn union(out: &mut String, types: &[Type], ty: &Type, variants: &[Variant]) {
    for v in variants {
        match &v.tag {
            Some(tag) => class(out, types, &v.class, Some(tag), &v.fields, &v.doc),
            // A key may share its name with its type, which the class form
            // cannot express.
            None => {
                let (class, Field { name, kind, .. }) = (&v.class, &v.fields[0]);
                let kind = hint(types, kind);
                let _ = write!(
                    out,
                    "\n{class} = TypedDict(\"{class}\", {{\"{name}\": {kind}}})\n"
                );
            }
        }
    }
    out.push('\n');
    comment(out, &ty.doc);
    let _ = writeln!(out, "{} = Union[", ty.name);
    for v in variants {
        let _ = writeln!(out, "    {},", v.class);
    }
    out.push_str("]\n");
}

fn class(
    out: &mut String,
    types: &[Type],
    name: &str,
    tag: Option<&String>,
    fields: &[Field],
    doc: &Option<String>,
) {
    let _ = write!(out, "\nclass {name}(TypedDict):\n");
    docstring(out, doc);
    if let Some(tag) = tag {
        let _ = writeln!(out, "    type: Literal[\"{tag}\"]");
    }
    for field in fields {
        let kind = hint(types, &field.kind);
        let _ = match field.required {
            true => writeln!(out, "    {}: {kind}", field.name),
            false => writeln!(out, "    {}: NotRequired[{kind}]", field.name),
        };
        docstring(out, &field.doc);
    }
}

fn docstring(out: &mut String, doc: &Option<String>) {
    if let Some(doc) = doc {
        let end = if doc.contains('\n') { "\n    " } else { "" };
        let doc = doc.replace('\n', "\n    ").replace("\n    \n", "\n\n");
        let _ = writeln!(out, "    \"\"\"{doc}{end}\"\"\"");
    }
}

fn comment(out: &mut String, doc: &Option<String>) {
    for line in doc.iter().flat_map(|doc| doc.lines()) {
        let _ = writeln!(out, "{}", format!("# {line}").trim_end());
    }
}

fn hint(types: &[Type], kind: &Kind) -> String {
    match kind {
        Kind::Str => "str".into(),
        Kind::Int { .. } => "int".into(),
        Kind::Float => "float".into(),
        Kind::Bool => "bool".into(),
        Kind::Bytes => "bytes".into(),
        Kind::Null => "None".into(),
        Kind::List(inner) => format!("list[{}]", hint(types, inner)),
        Kind::Optional(inner) => format!("{} | None", hint(types, inner)),
        // A code comes back as a plain number, and either is taken.
        Kind::Named(name) => match types.iter().find(|t| t.name == *name).map(|t| &t.shape) {
            Some(Shape::Choice(_)) => format!("{name} | int"),
            _ => name.clone(),
        },
    }
}
