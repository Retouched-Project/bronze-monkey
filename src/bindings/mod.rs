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
mod payloads;
mod python;
mod typescript;
#[cfg(target_arch = "wasm32")]
mod wasm;

use rmpv::Value;
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value as Json};
use std::collections::BTreeSet;
use std::path::Path;

use payloads::{Optional, Samples};

const UPDATE: &str = "UPDATE_BINDINGS=1 cargo test bindings";

enum Kind {
    Str,
    Int { min: i64, max: i64 },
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
    doc: Option<String>,
}

/// A type that crosses on its own, and not only as part of another.
struct Root {
    name: String,
    round_trip: fn(&[u8]) -> Result<Vec<u8>, String>,
    #[cfg(target_arch = "wasm32")]
    through_javascript: fn(&[u8]) -> (wasm_bindgen::JsValue, Vec<u8>),
}

impl Root {
    fn round_trip(&self, sample: &Value) -> Value {
        let back = (self.round_trip)(&rmp_serde::to_vec(sample).unwrap())
            .unwrap_or_else(|e| panic!("{} does not take {sample}: {e}", self.name));
        payloads::widened(rmpv::decode::read_value(&mut &back[..]).unwrap())
    }

    #[cfg(target_arch = "wasm32")]
    fn through_javascript(&self, sample: &Value) -> (wasm_bindgen::JsValue, Value) {
        let (js, back) = (self.through_javascript)(&rmp_serde::to_vec(sample).unwrap());
        let back = rmpv::decode::read_value(&mut &back[..]).unwrap();
        (js, payloads::widened(back))
    }
}

fn round_trip<T: Serialize + DeserializeOwned>(payload: &[u8]) -> Result<Vec<u8>, String> {
    let value: T = rmp_serde::from_slice(payload).map_err(|e| e.to_string())?;
    rmp_serde::to_vec_named(&value).map_err(|e| e.to_string())
}

#[cfg(target_arch = "wasm32")]
fn through_javascript<T>(payload: &[u8]) -> (wasm_bindgen::JsValue, Vec<u8>)
where
    T: Serialize + DeserializeOwned,
{
    use crate::engine::wasm::{from_js, to_js};
    let value: T = rmp_serde::from_slice(payload).unwrap();
    let js = to_js(&value).unwrap();
    let back: T = from_js(js.clone()).unwrap();
    (js, rmp_serde::to_vec_named(&back).unwrap())
}

struct Schemas {
    roots: Vec<Root>,
    definitions: Map<String, Json>,
}

macro_rules! schemas {
    ($settings:expr, $($ty:ty),+ $(,)?) => {{
        let mut generator = $settings.into_generator();
        let roots = vec![$(root::<$ty>(&mut generator)),+];
        Schemas { roots, definitions: generator.take_definitions(true) }
    }};
}

fn root<T>(generator: &mut SchemaGenerator) -> Root
where
    T: JsonSchema + Serialize + DeserializeOwned,
{
    generator.subschema_for::<T>();
    Root {
        name: T::schema_name().into_owned(),
        round_trip: round_trip::<T>,
        #[cfg(target_arch = "wasm32")]
        through_javascript: through_javascript::<T>,
    }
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
    let mut reader = Reader {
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
    for root in taken.roots.iter().chain(&given.roots) {
        reader.visit(&root.name);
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

fn find<'a>(types: &'a [Type], name: &str) -> &'a Type {
    let found = types.iter().find(|ty| ty.name == name);
    found.unwrap_or_else(|| panic!("nothing is called {name}"))
}

/// What fits, which is never more than JavaScript can count to.
fn integer(format: &str) -> Kind {
    const SAFE: i64 = (1 << 53) - 1;
    let most = |bits: u32| if bits > 53 { SAFE } else { (1 << bits) - 1 };
    let bits = |prefix| {
        format
            .strip_prefix(prefix)
            .map(|n: &str| n.parse().unwrap())
    };
    match (bits("uint"), bits("int")) {
        (Some(bits), _) => Kind::Int {
            min: 0,
            max: most(bits),
        },
        (_, Some(bits)) => Kind::Int {
            min: (-most(bits - 1) - 1).max(-SAFE),
            max: most(bits - 1),
        },
        _ => panic!("no binding knows how to write a {format}"),
    }
}

struct Reader {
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
            (Some("integer"), Some(format)) => integer(format),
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
    check_bytes(file, write(&current).into_bytes());
}

fn check_bytes(file: &str, fresh: Vec<u8>) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    if std::fs::read(&path).is_ok_and(|current| current == fresh) {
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

fn samples() -> Vec<(String, Vec<Value>)> {
    let mut roots = taken().roots;
    let known: BTreeSet<String> = roots.iter().map(|root| root.name.clone()).collect();
    roots.extend(
        given()
            .roots
            .into_iter()
            .filter(|r| !known.contains(&r.name)),
    );
    payloads::all(&types(), &roots)
}

#[test]
fn every_payload_is_what_its_type_says() {
    let types = types();
    for root in taken().roots.iter().chain(&given().roots) {
        for sample in Samples::new(&types, Optional::Tried).of(&root.name) {
            assert_eq!(root.round_trip(&sample), sample, "{}", root.name);
        }
    }
}

#[test]
fn what_a_caller_leaves_out_gets_its_default() {
    let types = types();
    for root in taken().roots {
        let given = Samples::new(&types, Optional::LeftOut).of(&root.name);
        let meant = Samples::new(&types, Optional::Defaulted).of(&root.name);
        for (given, meant) in given.iter().zip(meant) {
            assert_eq!(root.round_trip(given), meant, "{}", root.name);
        }
    }
}

#[test]
fn the_payloads_are_up_to_date() {
    let payloads = samples();
    check("tests/payloads/payloads.py", |_| {
        payloads::python(&payloads)
    });
    check_bytes(
        "tests/payloads/payloads.msgpack",
        payloads::msgpack(&payloads),
    );
}

#[test]
fn every_wasm_function_is_named_the_way_javascript_does() {
    let source = include_str!("../engine/wasm.rs");
    for (before, after) in source
        .match_indices("pub fn ")
        .map(|(i, _)| source.split_at(i))
    {
        let name = after[7..].split(['(', '<']).next().unwrap();
        let wanted = format!("js_name = {}", camel_case(name));
        let attributes = before.rsplit("\n\n").next().unwrap();
        assert!(
            name == camel_case(name) || attributes.contains(&wanted),
            "{name} has no {wanted}"
        );
    }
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
