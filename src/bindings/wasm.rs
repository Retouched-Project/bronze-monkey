// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

//! The payloads as JavaScript values
//!
//! Only a wasm build names its keys the way JavaScript does, and only there do
//! values really become JavaScript ones. Run: `wasm-pack test --node`

use super::{Field, Kind, Optional, Samples, Shape, Type, given, taken, types};
use js_sys::{Array, Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn every_key_is_named_the_way_javascript_does() {
    for ty in types() {
        let fields: Vec<&Field> = match &ty.shape {
            Shape::Choice(_) => continue,
            Shape::Struct(fields) => fields.iter().collect(),
            Shape::Union(variants) => variants.iter().flat_map(|v| &v.fields).collect(),
        };
        for field in fields {
            assert!(!field.name.contains('_'), "{}.{}", ty.name, field.name);
        }
    }
}

#[wasm_bindgen_test]
fn every_payload_is_the_javascript_value_its_type_says() {
    let types = types();
    for root in taken().roots.iter().chain(&given().roots) {
        for sample in Samples::new(&types, Optional::Tried).of(&root.name) {
            let (js, back) = root.through_javascript(&sample);
            matches(&types, &Kind::Named(root.name.clone()), &js, &root.name);
            assert_eq!(back, sample, "{}", root.name);
        }
    }
}

fn matches(types: &[Type], kind: &Kind, js: &JsValue, at: &str) {
    let right = match kind {
        Kind::Str => js.is_string(),
        Kind::Int { .. } | Kind::Float => js.as_f64().is_some(),
        Kind::Bool => js.as_bool().is_some(),
        Kind::Bytes => js.is_instance_of::<Uint8Array>(),
        Kind::Null => js.is_undefined(),
        Kind::Optional(inner) => {
            if !js.is_undefined() {
                matches(types, inner, js, at);
            }
            true
        }
        Kind::List(inner) => {
            for item in js.unchecked_ref::<Array>().iter() {
                matches(types, inner, &item, at);
            }
            Array::is_array(js)
        }
        Kind::Named(name) => match &super::find(types, name).shape {
            Shape::Choice(members) => members.iter().any(|(_, code)| *js == *code as f64),
            Shape::Struct(fields) => has_fields(types, fields, None, js, at),
            Shape::Union(variants) => variants.iter().any(|v| {
                let chosen = match &v.tag {
                    Some(tag) => get(js, "type") == tag.as_str(),
                    None => Reflect::has(js, &v.fields[0].name.as_str().into()).unwrap(),
                };
                chosen && has_fields(types, &v.fields, v.tag.as_deref(), js, at)
            }),
        },
    };
    assert!(right, "{at} is {js:?}");
}

/// Every key is there, even one without a value, and there are no others.
fn has_fields(types: &[Type], fields: &[Field], tag: Option<&str>, js: &JsValue, at: &str) -> bool {
    for field in fields {
        let at = format!("{at}.{}", field.name);
        assert!(
            Reflect::has(js, &field.name.as_str().into()).unwrap(),
            "{at}"
        );
        matches(types, &field.kind, &get(js, &field.name), &at);
    }
    let keys = Object::keys(js.unchecked_ref::<Object>()).length() as usize;
    assert_eq!(keys, fields.len() + tag.iter().len(), "{at} is {js:?}");
    true
}

fn get(js: &JsValue, key: &str) -> JsValue {
    Reflect::get(js, &key.into()).unwrap()
}
