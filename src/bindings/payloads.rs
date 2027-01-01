// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! Sample payloads
//!
//! Made from the same descriptions the types are written from, then put through
//! the library, so a description that does not match the data fails here. What
//! comes out is checked in for the other languages to read.

use super::{Field, Kind, Shape, Type, UPDATE};
use rmpv::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Optional {
    Tried,
    LeftOut,
    Defaulted,
}

pub(super) struct Samples<'a> {
    types: &'a [Type],
    optional: Optional,
    seen: BTreeSet<String>,
}

impl<'a> Samples<'a> {
    pub(super) fn new(types: &'a [Type], optional: Optional) -> Self {
        Self {
            types,
            optional,
            seen: BTreeSet::new(),
        }
    }

    /// Enough values to see every variant, every code, every field with and
    /// without a value, and both ends of every number. After the first time, a
    /// type shows only its first value, which also ends the ones that can hold
    /// themselves.
    pub(super) fn of(&mut self, name: &str) -> Vec<Value> {
        let first_time = self.seen.insert(name.to_string());
        match &super::find(self.types, name).shape {
            Shape::Choice(members) if first_time => {
                members.iter().map(|(_, code)| (*code).into()).collect()
            }
            Shape::Choice(members) => vec![members[0].1.into()],
            Shape::Struct(fields) if first_time => self.maps(None, fields),
            Shape::Struct(fields) => self.maps(None, fields)[..1].to_vec(),
            Shape::Union(variants) if first_time => variants
                .iter()
                .flat_map(|v| self.maps(v.tag.as_deref(), &v.fields))
                .collect(),
            Shape::Union(variants) => {
                let first = &variants[0];
                self.maps(first.tag.as_deref(), &first.fields)[..1].to_vec()
            }
        }
    }

    /// As many maps as the field with the most values needs. The others start
    /// over when they run out.
    fn maps(&mut self, tag: Option<&str>, fields: &[Field]) -> Vec<Value> {
        let mut columns: Vec<(&str, Vec<Value>)> = Vec::new();
        columns.extend(tag.map(|tag| ("type", vec![tag.into()])));
        for field in fields {
            let values = match self.optional {
                Optional::LeftOut if !field.required => continue,
                Optional::Defaulted if !field.required => vec![default(field)],
                _ => self.values(&field.kind),
            };
            columns.push((&field.name, values));
        }
        let rows = columns.iter().map(|(_, values)| values.len()).max();
        (0..rows.unwrap_or(1))
            .map(|row| {
                let value = |values: &Vec<Value>| values[row % values.len()].clone();
                Value::Map(
                    columns
                        .iter()
                        .map(|(name, values)| ((*name).into(), value(values)))
                        .collect(),
                )
            })
            .collect()
    }

    fn values(&mut self, kind: &Kind) -> Vec<Value> {
        match kind {
            Kind::Str => vec!["é🎮".into(), "".into()],
            Kind::Int { min, max } => vec![(*min).into(), (*max).into()],
            Kind::Float => vec![(-0.5).into(), 16777216.0.into()],
            Kind::Bool => vec![true.into(), false.into()],
            Kind::Bytes => vec![Value::Binary(vec![0, 127, 128, 255]), Value::Binary(vec![])],
            Kind::Null => vec![Value::Nil],
            Kind::List(inner) => vec![Value::Array(self.values(inner)), Value::Array(vec![])],
            Kind::Optional(inner) => {
                let mut values = self.values(inner);
                values.push(Value::Nil);
                values
            }
            Kind::Named(name) => self.of(name),
        }
    }
}

fn default(field: &Field) -> Value {
    match &field.default {
        Some(default) => rmpv::ext::to_value(default).unwrap(),
        None => Value::Nil,
    }
}

/// The same value, with every fraction as wide as it gets. Only a language that
/// asks can tell the two widths apart, and none of ours do.
pub(super) fn widened(value: Value) -> Value {
    match value {
        Value::F32(f) => Value::F64(f.into()),
        Value::Array(items) => Value::Array(items.into_iter().map(widened).collect()),
        Value::Map(entries) => Value::Map(
            entries
                .into_iter()
                .map(|(key, value)| (key, widened(value)))
                .collect(),
        ),
        other => other,
    }
}

/// Every type the library takes or gives, by name, with its samples as the
/// library itself writes them.
pub(super) fn all(types: &[Type], roots: &[super::Root]) -> Vec<(String, Vec<Value>)> {
    roots
        .iter()
        .map(|root| {
            let samples = Samples::new(types, Optional::Tried).of(&root.name);
            (
                root.name.clone(),
                samples
                    .iter()
                    .map(|sample| root.round_trip(sample))
                    .collect(),
            )
        })
        .collect()
}

pub(super) fn msgpack(payloads: &[(String, Vec<Value>)]) -> Vec<u8> {
    let map = payloads
        .iter()
        .map(|(name, samples)| (name.as_str().into(), Value::Array(samples.clone())))
        .collect();
    let mut out = Vec::new();
    rmpv::encode::write_value(&mut out, &Value::Map(map)).unwrap();
    out
}

pub(super) fn python(payloads: &[(String, Vec<Value>)]) -> String {
    let mut out = format!(
        "\
# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

# Generated from the Rust types. Do not edit by hand. Run: {UPDATE}

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import bronze_monkey as bm
"
    );
    for (name, samples) in payloads {
        // A code comes back as a plain number, and either is taken.
        let hint = match samples[0] {
            Value::Integer(_) => format!("bm.{name} | int"),
            _ => format!("bm.{name}"),
        };
        out.push_str(&format!("\n{name}: list[{hint}] = [\n"));
        for sample in samples {
            out.push_str("    ");
            literal(&mut out, sample);
            out.push_str(",\n");
        }
        out.push_str("]\n");
    }
    out
}

fn literal(out: &mut String, value: &Value) {
    let list = |out: &mut String, items: &[Value]| {
        for (i, item) in items.iter().enumerate() {
            out.push_str(if i == 0 { "" } else { ", " });
            literal(out, item);
        }
    };
    match value {
        Value::Nil => out.push_str("None"),
        Value::Boolean(true) => out.push_str("True"),
        Value::Boolean(false) => out.push_str("False"),
        Value::String(text) => out.push_str(&format!("{:?}", text.as_str().unwrap())),
        Value::Binary(bytes) => {
            let bytes: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
            out.push_str(&format!("b\"{bytes}\""));
        }
        Value::F64(f) => out.push_str(&format!("{f:?}")),
        Value::Array(items) => {
            out.push('[');
            list(out, items);
            out.push(']');
        }
        Value::Map(entries) => {
            out.push('{');
            for (i, (key, value)) in entries.iter().enumerate() {
                out.push_str(if i == 0 { "" } else { ", " });
                literal(out, key);
                out.push_str(": ");
                literal(out, value);
            }
            out.push('}');
        }
        other => out.push_str(&other.to_string()),
    }
}
