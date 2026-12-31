// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! Generated types
//!
//! Every type that crosses a binding is defined once, in Rust. This reads those
//! definitions and writes them out for the languages that see them as plain
//! data. The results are checked in, and these tests fail when a definition has
//! changed without them. To write them again:
//!
//! `UPDATE_BINDINGS=1 cargo test bindings`

mod dart;
mod python;
mod typescript;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde_json::{Map, Value as Json};
use std::collections::BTreeSet;
use std::path::Path;

const UPDATE: &str = "UPDATE_BINDINGS=1 cargo test bindings";

enum Kind {
    Str,
    Int,
    Float,
    Bool,
    Bytes,
    Null,
    List(Box<Kind>),
    Optional(Box<Kind>),
    Named(String),
}

struct Field {
    name: String,
    kind: Kind,
    /// Whether the key is always there. A type the library takes may leave out
    /// what it has a default for, one it only gives never leaves out anything.
    required: bool,
    default: Option<Json>,
    doc: Option<String>,
}

struct Variant {
    /// The variant's name with the last word of the enum's, so `Touch` in
    /// `Event` is a `TouchEvent`.
    class: String,
    /// The value of the `type` key. Without one, the variant is an object whose
    /// only key is its name.
    tag: Option<String>,
    fields: Vec<Field>,
    doc: Option<String>,
}

enum Shape {
    Choice(Vec<(String, i64)>),
    Struct(Vec<Field>),
    Union(Vec<Variant>),
}

struct Type {
    name: String,
    shape: Shape,
    /// Whether the library is ever handed one.
    taken: bool,
    /// Whether the library ever hands one out.
    given: bool,
    doc: Option<String>,
}

struct Schemas {
    roots: Vec<String>,
    definitions: Map<String, Json>,
}

macro_rules! schemas {
    ($settings:expr, $($ty:ty),+ $(,)?) => {{
        let mut generator = $settings.into_generator();
        let roots = vec![$(root::<$ty>(&mut generator)),+];
        Schemas { roots, definitions: generator.take_definitions(true) }
    }};
}

fn root<T: JsonSchema>(generator: &mut SchemaGenerator) -> String {
    generator.subschema_for::<T>();
    T::schema_name().into_owned()
}

/// What a caller hands to the library.
fn taken() -> Schemas {
    schemas!(
        SchemaSettings::draft2020_12().for_deserialize(),
        crate::devices::device_core::DeviceCore,
        crate::config::EngineConfig,
        crate::engine::events::Arrival,
        crate::engine::events::Command,
        crate::inspect::WireView,
        crate::link::LinkRole,
        crate::logging::LogLevel,
    )
}

/// What the library hands to a caller.
fn given() -> Schemas {
    schemas!(
        SchemaSettings::draft2020_12().for_serialize(),
        crate::engine::events::ProcessOutput,
        crate::engine::device_registry::DeviceRecord,
        crate::controls::assembler::SchemeOffer,
        crate::link::HandshakeOutcome,
        crate::link::crossdomain::Sniff,
        crate::inspect::WireView,
        crate::logging::LogDrain,
        crate::version::VersionInfo,
        crate::error::ErrorCode,
    )
}

/// Every type that crosses, each after the ones it is made of.
fn types() -> Vec<Type> {
    let (taken, given) = (taken(), given());
    let names = |schemas: &Schemas| schemas.definitions.keys().cloned().collect();
    let mut reader = Reader {
        taken: names(&taken),
        given: names(&given),
        definitions: given.definitions,
        seen: BTreeSet::new(),
        types: Vec::new(),
    };
    // A type that goes both ways is described the way the library takes it,
    // so that what came out can be handed back in.
    for (name, schema) in taken.definitions {
        if let Some(given) = reader.definitions.get(&name) {
            assert_eq!(
                without_defaults(given),
                without_defaults(&schema),
                "{name} is not the same type in both directions"
            );
        }
        reader.definitions.insert(name, schema);
    }
    for name in taken.roots.into_iter().chain(given.roots) {
        reader.visit(&name);
    }
    let mut names = BTreeSet::new();
    for ty in &reader.types {
        assert!(names.insert(&ty.name), "two types are called {}", ty.name);
        if let Shape::Union(variants) = &ty.shape {
            for v in variants {
                assert!(names.insert(&v.class), "two types are called {}", v.class);
            }
        }
    }
    reader.types
}

fn without_defaults(schema: &Json) -> Json {
    match schema {
        Json::Object(map) => map
            .iter()
            .filter(|(key, _)| !matches!(key.as_str(), "required" | "default"))
            .map(|(key, value)| (key.clone(), without_defaults(value)))
            .collect(),
        Json::Array(items) => items.iter().map(without_defaults).collect(),
        other => other.clone(),
    }
}

fn reference(schema: &Json) -> Option<&str> {
    schema["$ref"].as_str()?.strip_prefix("#/$defs/")
}

fn doc(schema: &Json) -> Option<String> {
    schema["description"].as_str().map(str::to_string)
}

fn properties(schema: &Json) -> impl Iterator<Item = (&String, &Json)> {
    schema["properties"].as_object().into_iter().flatten()
}

fn last_word(name: &str) -> &str {
    &name[name.rfind(char::is_uppercase).unwrap_or(0)..]
}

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

struct Reader {
    taken: BTreeSet<String>,
    given: BTreeSet<String>,
    definitions: Map<String, Json>,
    seen: BTreeSet<String>,
    types: Vec<Type>,
}

impl Reader {
    fn visit(&mut self, name: &str) {
        if !self.seen.insert(name.to_string()) {
            return;
        }
        let schema = &self.definitions[name];
        let ty = Type {
            name: name.to_string(),
            shape: self.shape(name, schema),
            taken: self.taken.contains(name),
            given: self.given.contains(name),
            doc: doc(schema),
        };
        let fields: Vec<&Field> = match &ty.shape {
            Shape::Choice(_) => Vec::new(),
            Shape::Struct(fields) => fields.iter().collect(),
            Shape::Union(variants) => variants.iter().flat_map(|v| &v.fields).collect(),
        };
        for field in fields {
            let mut kind = &field.kind;
            while let Kind::List(inner) | Kind::Optional(inner) = kind {
                kind = inner;
            }
            if let Kind::Named(name) = kind {
                self.visit(name);
            }
        }
        self.types.push(ty);
    }

    fn shape(&self, name: &str, schema: &Json) -> Shape {
        if let (Some(names), Some(codes)) = (schema["names"].as_array(), schema["enum"].as_array())
        {
            let names = names.iter().filter_map(Json::as_str).map(str::to_string);
            return Shape::Choice(names.zip(codes.iter().filter_map(Json::as_i64)).collect());
        }
        if let Some(variants) = schema["oneOf"].as_array() {
            let suffix = last_word(name);
            return Shape::Union(variants.iter().map(|v| self.variant(suffix, v)).collect());
        }
        if schema["properties"].is_object() {
            return Shape::Struct(self.fields(schema));
        }
        panic!("no binding knows how to write {name}: {schema}")
    }

    fn variant(&self, suffix: &str, schema: &Json) -> Variant {
        if let Some(tag) = schema["properties"]["type"]["const"].as_str() {
            // A variant made of a struct has that struct's fields as its own.
            let inner = reference(schema).map(|name| &self.definitions[name]);
            return Variant {
                class: format!("{tag}{suffix}"),
                tag: Some(tag.to_string()),
                fields: self.fields(inner.unwrap_or(schema)),
                doc: doc(schema).or_else(|| inner.and_then(doc)),
            };
        }
        let mut fields = self.fields(schema);
        assert_eq!(fields.len(), 1, "a variant with no tag: {schema}");
        Variant {
            class: format!("{}{suffix}", fields[0].name),
            tag: None,
            doc: doc(schema).or_else(|| fields[0].doc.take()),
            fields,
        }
    }

    fn fields(&self, schema: &Json) -> Vec<Field> {
        let required = schema["required"].as_array();
        properties(schema)
            .filter(|(_, property)| property["const"].is_null())
            .map(|(name, property)| Field {
                name: name.clone(),
                kind: self.kind(property),
                required: required.is_some_and(|names| names.contains(&name.as_str().into())),
                default: property.get("default").cloned(),
                doc: doc(property),
            })
            .collect()
    }

    fn kind(&self, schema: &Json) -> Kind {
        if let Some(name) = reference(schema) {
            return match self.definitions[name]["type"].as_str() {
                Some("null") => Kind::Null,
                _ => Kind::Named(name.to_string()),
            };
        }
        if let Some([inner, null]) = schema["anyOf"].as_array().map(Vec::as_slice) {
            assert_eq!(null["type"], "null", "a choice of two types: {schema}");
            return Kind::Optional(Box::new(self.kind(inner)));
        }
        if let Some([inner, null]) = schema["type"].as_array().map(Vec::as_slice) {
            assert_eq!(null, "null", "a choice of two types: {schema}");
            let mut schema = schema.clone();
            schema["type"] = inner.clone();
            return Kind::Optional(Box::new(self.kind(&schema)));
        }
        match (schema["type"].as_str(), schema["format"].as_str()) {
            (Some("string"), Some("bytes")) => Kind::Bytes,
            (Some("string"), None) => Kind::Str,
            (Some("boolean"), None) => Kind::Bool,
            (Some("integer"), Some(_)) => Kind::Int,
            (Some("number"), Some(_)) => Kind::Float,
            (Some("array"), None) => {
                let items = &schema["items"];
                assert_ne!(
                    items["format"], "uint8",
                    "bytes would cross as a list of numbers, see types/bytes.rs"
                );
                Kind::List(Box::new(self.kind(items)))
            }
            _ => panic!("no binding knows how to write {schema}"),
        }
    }
}

fn check(file: &str, write: impl FnOnce(&str) -> String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    let fresh = write(&current);
    if current == fresh {
        return;
    }
    assert!(
        std::env::var_os("UPDATE_BINDINGS").is_some(),
        "{file} no longer matches the Rust types. Run: {UPDATE}"
    );
    std::fs::write(&path, fresh).unwrap();
}

#[test]
fn the_python_types_are_up_to_date() {
    check("bronze_monkey.pyi", |stub| python::write(stub, &types()));
}

#[test]
fn the_typescript_types_are_up_to_date() {
    check("src/engine/wasm.d.ts", |_| typescript::write(&types()));
}

#[test]
fn the_dart_types_are_up_to_date() {
    check("bronze_monkey.dart", |_| dart::write(&types()));
}

/// A signature that names a type nobody wrote would pass for `any` in a project
/// that skips checking declaration files, which most do.
#[test]
fn every_type_a_wasm_signature_names_exists() {
    let written = typescript::write(&types());
    let source = include_str!("../engine/wasm.rs");
    for named in source.split("_type = \"").skip(1) {
        let named = &named[..named.find('"').unwrap()];
        let name = named.trim_end_matches("[]");
        let exists = ["Uint8Array"].contains(&name)
            || written.contains(&format!("export interface {name} "))
            || written.contains(&format!("export type {name} "))
            || types()
                .iter()
                .any(|t| t.name == name && matches!(t.shape, Shape::Choice(_)));
        assert!(exists, "wasm.rs names {named}, which is not written");
    }
}
