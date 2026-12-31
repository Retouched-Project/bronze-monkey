// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

use super::{Field, Kind, Shape, Type, UPDATE, Variant, camel_case};
use serde_json::Value as Json;
use std::fmt::Write;

/// The classes read and write the maps that msgpack decodes to and encodes
/// from, so the file needs no package of its own.
pub(super) fn write(types: &[Type]) -> String {
    let mut out = format!(
        "\
// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

// Generated from the Rust types. Do not edit by hand. Run: {UPDATE}
// ignore_for_file: type=lint

import 'dart:typed_data';

T? _optional<T>(Object? value, T Function(Object value) read) =>
    value == null ? null : read(value);
"
    );
    for ty in types {
        match &ty.shape {
            Shape::Choice(members) => choice(&mut out, ty, members),
            Shape::Struct(fields) => {
                let class = Class {
                    types,
                    ty,
                    parent: None,
                    tag: None,
                    name: &ty.name,
                };
                class.write(&mut out, fields, &ty.doc);
            }
            Shape::Union(variants) => union(&mut out, types, ty, variants),
        }
    }
    out
}

fn choice(out: &mut String, ty: &Type, members: &[(String, i64)]) {
    let name = &ty.name;
    out.push('\n');
    comment(out, "", &ty.doc);
    let _ = writeln!(out, "enum {name} {{");
    for (i, (member, code)) in members.iter().enumerate() {
        let end = if i + 1 == members.len() { ';' } else { ',' };
        let _ = writeln!(out, "  {member}({code}){end}");
    }
    let _ = write!(
        out,
        "
  final int value;
  const {name}(this.value);

  static {name} fromValue(int value) => switch (value) {{
"
    );
    for (member, code) in members {
        let _ = writeln!(out, "    {code} => {member},");
    }
    let _ = write!(
        out,
        "    _ => throw FormatException('No {name} has the value $value'),
  }};
}}
"
    );
}

fn union(out: &mut String, types: &[Type], ty: &Type, variants: &[Variant]) {
    let name = &ty.name;
    out.push('\n');
    comment(out, "", &ty.doc);
    let _ = write!(out, "sealed class {name} {{\n  const {name}();\n");
    if ty.given {
        let tagged = variants.iter().all(|v| v.tag.is_some());
        let key = if tagged { "['type']" } else { ".keys.single" };
        let _ = write!(
            out,
            "\n  factory {name}.fromMap(Map map) => switch (map{key}) {{\n"
        );
        for v in variants {
            let class = &v.class;
            let _ = match (&v.tag, v.fields.as_slice()) {
                (Some(tag), []) => writeln!(out, "    '{tag}' => const {class}(),"),
                (Some(tag), _) => writeln!(out, "    '{tag}' => {class}.fromMap(map),"),
                (None, [field]) if matches!(field.kind, Kind::Null) => {
                    writeln!(out, "    '{}' => const {class}(),", field.name)
                }
                (None, fields) => {
                    let key = &fields[0].name;
                    let value = read(types, &fields[0].kind, &format!("map['{key}']"));
                    writeln!(out, "    '{key}' => {class}({value}),")
                }
            };
        }
        let _ = write!(
            out,
            "    final other => throw FormatException('No {name} is called $other'),\n  }};\n"
        );
    }
    if ty.taken {
        out.push_str("\n  Map<String, Object?> toMap();\n");
    }
    out.push_str("}\n");
    for v in variants {
        match &v.tag {
            Some(tag) => {
                let class = Class {
                    types,
                    ty,
                    parent: Some(name),
                    tag: Some(tag),
                    name: &v.class,
                };
                class.write(out, &v.fields, &v.doc);
            }
            None => wrapper(out, types, ty, v),
        }
    }
}

/// A variant without a tag is one value under the variant's name.
fn wrapper(out: &mut String, types: &[Type], ty: &Type, variant: &Variant) {
    let Variant { class, fields, .. } = variant;
    let Field { name, kind, .. } = &fields[0];
    out.push('\n');
    comment(out, "", &variant.doc);
    let _ = writeln!(out, "final class {class} extends {} {{", ty.name);
    let value = match kind {
        Kind::Null => {
            let _ = writeln!(out, "  const {class}();");
            "null".to_string()
        }
        kind => {
            let _ = write!(
                out,
                "  final {} value;\n\n  const {class}(this.value);\n",
                hint(kind)
            );
            written(types, kind, "value", ".")
        }
    };
    if ty.taken {
        let _ = write!(
            out,
            "\n  @override\n  Map<String, Object?> toMap() => {{'{name}': {value}}};\n"
        );
    }
    out.push_str("}\n");
}

struct Class<'a> {
    types: &'a [Type],
    /// The type it is, or is a variant of.
    ty: &'a Type,
    parent: Option<&'a str>,
    tag: Option<&'a str>,
    name: &'a str,
}

impl Class<'_> {
    fn write(&self, out: &mut String, fields: &[Field], doc: &Option<String>) {
        let name = self.name;
        out.push('\n');
        comment(out, "", doc);
        let _ = write!(out, "final class {name}");
        if let Some(parent) = self.parent {
            let _ = write!(out, " extends {parent}");
        }
        out.push_str(" {\n");
        for (i, field) in fields.iter().enumerate() {
            if i > 0 && field.doc.is_some() {
                out.push('\n');
            }
            comment(out, "  ", &field.doc);
            let _ = writeln!(
                out,
                "  final {} {};",
                hint(&field.kind),
                camel_case(&field.name)
            );
        }
        if !fields.is_empty() {
            out.push('\n');
        }
        self.constructor(out, fields);
        if self.ty.given && !fields.is_empty() {
            self.reader(out, fields);
        }
        if self.ty.taken {
            self.writer(out, fields);
        }
        out.push_str("}\n");
    }

    fn constructor(&self, out: &mut String, fields: &[Field]) {
        if fields.is_empty() {
            let _ = writeln!(out, "  const {}();", self.name);
            return;
        }
        let _ = writeln!(out, "  const {}({{", self.name);
        for field in fields {
            let name = camel_case(&field.name);
            let _ = match (&field.kind, field.required) {
                (Kind::Optional(_), _) => writeln!(out, "    this.{name},"),
                (_, true) => writeln!(out, "    required this.{name},"),
                (kind, false) => {
                    writeln!(out, "    this.{name} = {},", self.default(kind, field))
                }
            };
        }
        out.push_str("  });\n");
    }

    fn default(&self, kind: &Kind, field: &Field) -> String {
        let value = field.default.as_ref();
        let written = match (kind, value) {
            (Kind::Bool | Kind::Int | Kind::Float, Some(value)) => Some(value.to_string()),
            (Kind::Str, Some(Json::String(text))) if text.is_empty() => Some("''".into()),
            (Kind::Named(name), Some(value)) => members(self.types, name)
                .and_then(|members| members.iter().find(|(_, code)| *value == *code))
                .map(|(member, _)| format!("{name}.{member}")),
            _ => None,
        };
        written.unwrap_or_else(|| {
            panic!(
                "no binding knows how to write the default of {}.{}: {value:?}",
                self.name, field.name
            )
        })
    }

    fn reader(&self, out: &mut String, fields: &[Field]) {
        let _ = write!(out, "\n  {}.fromMap(Map map)", self.name);
        for (i, field) in fields.iter().enumerate() {
            let start = if i == 0 { "\n    : " } else { ",\n      " };
            let value = read(self.types, &field.kind, &format!("map['{}']", field.name));
            let _ = write!(out, "{start}{} = {value}", camel_case(&field.name));
        }
        out.push_str(";\n");
    }

    fn writer(&self, out: &mut String, fields: &[Field]) {
        out.push('\n');
        if self.parent.is_some() {
            out.push_str("  @override\n");
        }
        out.push_str("  Map<String, Object?> toMap() => {\n");
        if let Some(tag) = self.tag {
            let _ = writeln!(out, "    'type': '{tag}',");
        }
        for field in fields {
            let value = written(self.types, &field.kind, &camel_case(&field.name), ".");
            let _ = writeln!(out, "    '{}': {value},", field.name);
        }
        out.push_str("  };\n");
    }
}

fn comment(out: &mut String, indent: &str, doc: &Option<String>) {
    for line in doc.iter().flat_map(|doc| doc.lines()) {
        let _ = writeln!(out, "{}", format!("{indent}/// {line}").trim_end());
    }
}

fn members<'a>(types: &'a [Type], name: &str) -> Option<&'a [(String, i64)]> {
    match &types.iter().find(|ty| ty.name == name)?.shape {
        Shape::Choice(members) => Some(members),
        _ => None,
    }
}

fn hint(kind: &Kind) -> String {
    match kind {
        Kind::Str => "String".into(),
        Kind::Int => "int".into(),
        Kind::Float => "double".into(),
        Kind::Bool => "bool".into(),
        Kind::Bytes => "Uint8List".into(),
        Kind::Null => "Null".into(),
        Kind::List(inner) => format!("List<{}>", hint(inner)),
        Kind::Optional(inner) => format!("{}?", hint(inner)),
        Kind::Named(name) => name.clone(),
    }
}

/// The expression that makes a field out of what msgpack decoded.
fn read(types: &[Type], kind: &Kind, value: &str) -> String {
    match kind {
        Kind::Named(name) if members(types, name).is_some() => {
            format!("{name}.fromValue({value} as int)")
        }
        Kind::Named(name) => format!("{name}.fromMap({value} as Map)"),
        Kind::List(inner) => format!(
            "[for (final item in {value} as List) {}]",
            read(types, inner, "item")
        ),
        Kind::Optional(inner) => match &**inner {
            Kind::Named(_) | Kind::List(_) => {
                format!(
                    "_optional({value}, (value) => {})",
                    read(types, inner, "value")
                )
            }
            _ => format!("{value} as {}", hint(kind)),
        },
        _ => format!("{value} as {}", hint(kind)),
    }
}

/// The expression that makes what msgpack encodes out of a field.
fn written(types: &[Type], kind: &Kind, value: &str, access: &str) -> String {
    match kind {
        Kind::Named(name) if members(types, name).is_some() => format!("{value}{access}value"),
        Kind::Named(_) => format!("{value}{access}toMap()"),
        Kind::List(inner) => match written(types, inner, "item", ".") {
            item if item == "item" => value.to_string(),
            item => format!("{value}{access}map((item) => {item}).toList()"),
        },
        Kind::Optional(inner) => written(types, inner, value, "?."),
        _ => value.to_string(),
    }
}
