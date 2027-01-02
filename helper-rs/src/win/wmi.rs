//! Persistent WMI connection. Scan queries stay in-process instead of spawning PowerShell.

#![cfg(windows)]

use serde_json::{Map, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use wmi::{COMLibrary, Variant, WMIConnection};

thread_local! {
    static CON: RefCell<Option<WMIConnection>> = const { RefCell::new(None) };
}

pub fn query(wql: &str) -> Vec<Value> {
    CON.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            let Ok(com) = COMLibrary::new() else { return Vec::new() };
            let Ok(con) = WMIConnection::new(com) else { return Vec::new() };
            *slot = Some(con);
        }
        let Some(con) = slot.as_ref() else { return Vec::new() };
        let Ok(rows) = con.raw_query::<HashMap<String, Variant>>(wql) else { return Vec::new() };
        rows.into_iter().map(row_to_json).collect()
    })
}

pub fn query_namespace(namespace: &str, wql: &str) -> Vec<Value> {
    let path = namespace.replace('/', "\\");
    let Ok(com) = COMLibrary::new() else { return Vec::new() };
    let Ok(con) = WMIConnection::with_namespace_path(&path, com) else { return Vec::new() };
    let Ok(rows) = con.raw_query::<HashMap<String, Variant>>(wql) else { return Vec::new() };
    rows.into_iter().map(row_to_json).collect()
}

fn row_to_json(row: HashMap<String, Variant>) -> Value {
    let mut map = Map::new();
    for (key, value) in row {
        map.insert(key, variant_json(value));
    }
    Value::Object(map)
}

fn variant_json(value: Variant) -> Value {
    match value {
        Variant::Empty | Variant::Null => Value::Null,
        Variant::String(text) => Value::String(text),
        Variant::I1(v) => Value::from(v),
        Variant::I2(v) => Value::from(v),
        Variant::I4(v) => Value::from(v),
        Variant::I8(v) => Value::from(v),
        Variant::UI1(v) => Value::from(v),
        Variant::UI2(v) => Value::from(v),
        Variant::UI4(v) => Value::from(v),
        Variant::UI8(v) => Value::from(v),
        Variant::R4(v) => Value::from(v),
        Variant::R8(v) => Value::from(v),
        Variant::Bool(v) => Value::Bool(v),
        other => Value::String(format!("{other:?}")),
    }
}
