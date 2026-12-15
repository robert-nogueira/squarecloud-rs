use serde_json::{Value, json};

/// Generates all meaningful JSON value variations from an OpenAPI schema node.
///
/// For enums, one item per variant. For nullable fields, null plus the real
/// value. For booleans, both false and true. For objects, one base object
/// with all properties set, plus one extra object per field that has more
/// than one variant (with that field swapped to its alternate value).
/// Arrays hold a single [`representative_value`] of their items, so item
/// types are checked without multiplying the variants of the parent. Scalars
/// produce a single item.
pub fn generate_json_variants_from_schema(
    schema: &Value,
    schemas: &Value,
) -> Vec<Value> {
    if let Some(ref_path) = schema.get("$ref").and_then(|v| v.as_str()) {
        let name = ref_path.trim_start_matches("#/components/schemas/");
        return generate_json_variants_from_schema(
            &schemas[name].clone(),
            schemas,
        );
    }

    if let Some(c) = schema.get("const") {
        return vec![c.clone()];
    }

    if let Some(variants) = schema.get("enum").and_then(|v| v.as_array()) {
        return variants.clone();
    }

    // oneOf: generate variants for each sub-schema and concatenate them all.
    if let Some(one_of) = schema.get("oneOf").and_then(|v| v.as_array()) {
        return one_of
            .iter()
            .flat_map(|s| generate_json_variants_from_schema(s, schemas))
            .collect();
    }

    let type_val = schema.get("type");

    if let Some(arr) = type_val.and_then(|t| t.as_array()) {
        let mut results = vec![Value::Null];
        if let Some(t) =
            arr.iter().find(|t| *t != "null").and_then(|t| t.as_str())
        {
            results
                .extend(generate_json_variants_from_type(t, schema, schemas));
        }
        return results;
    }

    match type_val.and_then(|t| t.as_str()) {
        Some(t) => generate_json_variants_from_type(t, schema, schemas),
        None => vec![Value::Null],
    }
}

fn generate_json_variants_from_type(
    type_str: &str,
    schema: &Value,
    schemas: &Value,
) -> Vec<Value> {
    match type_str {
        "object" => {
            let props = match schema
                .get("properties")
                .and_then(|p| p.as_object())
            {
                Some(p) => p,
                None => return vec![Value::Object(serde_json::Map::new())],
            };

            let required: std::collections::HashSet<&str> = schema
                .get("required")
                .and_then(|r| r.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
                .unwrap_or_default();

            // Build the cartesian product of all field variants. For optional
            // fields, also include a combination where the field is absent so
            // that missing required fields in Rust structs are caught.
            let mut combinations: Vec<serde_json::Map<String, Value>> =
                vec![serde_json::Map::new()];

            for (field, field_schema) in props {
                let field_variants =
                    generate_json_variants_from_schema(field_schema, schemas);
                let mut next = Vec::new();
                for existing in &combinations {
                    for variant in &field_variants {
                        let mut combo = existing.clone();
                        combo.insert(field.clone(), variant.clone());
                        next.push(combo);
                    }
                    if !required.contains(field.as_str()) {
                        next.push(existing.clone());
                    }
                }
                combinations = next;
            }

            combinations.into_iter().map(Value::Object).collect()
        }
        "boolean" => vec![json!(false), json!(true)],
        "array" => vec![Value::Array(
            schema
                .get("items")
                .map(|items| vec![representative_value(items, schemas)])
                .unwrap_or_default(),
        )],
        "string" => {
            vec![match schema.get("format").and_then(|f| f.as_str()) {
                Some("date-time") => json!("2024-01-01T00:00:00Z"),
                Some("email") => json!("test@example.com"),
                _ => json!(""),
            }]
        }
        "integer" => vec![json!(0)],
        "number" => vec![json!(0.0)],
        _ => vec![Value::Null],
    }
}

/// One value for a schema node with every property present and no nulls:
/// the item placed in generated arrays.
pub fn representative_value(schema: &Value, schemas: &Value) -> Value {
    if let Some(ref_path) = schema.get("$ref").and_then(|v| v.as_str()) {
        let name = ref_path.trim_start_matches("#/components/schemas/");
        return representative_value(&schemas[name], schemas);
    }
    if let Some(c) = schema.get("const") {
        return c.clone();
    }
    if let Some(first) = schema
        .get("enum")
        .and_then(|v| v.as_array())
        .and_then(|v| v.first())
    {
        return first.clone();
    }
    if let Some(first) = schema
        .get("oneOf")
        .and_then(|v| v.as_array())
        .and_then(|v| v.first())
    {
        return representative_value(first, schemas);
    }
    let type_str = match schema.get("type") {
        Some(Value::Array(types)) => types
            .iter()
            .filter_map(|t| t.as_str())
            .find(|t| *t != "null"),
        Some(t) => t.as_str(),
        None => None,
    };
    match type_str {
        Some("object") => Value::Object(
            schema
                .get("properties")
                .and_then(|p| p.as_object())
                .map(|props| {
                    props
                        .iter()
                        .map(|(k, v)| {
                            (k.clone(), representative_value(v, schemas))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        ),
        Some("array") => Value::Array(
            schema
                .get("items")
                .map(|items| vec![representative_value(items, schemas)])
                .unwrap_or_default(),
        ),
        Some(t) => generate_json_variants_from_type(t, schema, schemas)
            .pop()
            .unwrap_or(Value::Null),
        None => Value::Null,
    }
}
