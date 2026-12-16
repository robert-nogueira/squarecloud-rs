//! Lists the response fields the spec documents that the crate's types
//! drop while decoding. A field missing here is not a failure: the API adds
//! fields often, and #[non_exhaustive] lets them land in a patch release.
//! The list goes to stdout and, when `SQUARECLOUD_FIELD_REPORT` names a
//! file, to that file, which the scheduled workflow posts as an issue.
//!
//! serde_ignored cannot see inside an untagged enum, which buffers its
//! input first. The network logs decode through one, so that route is read
//! with a copy of the nested wire shape; a unit test keeps the copy in step
//! with `NetworkLogEntry`.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use squarecloud::types::*;

fn resolve<'a>(schema: &'a Value, spec: &'a Value) -> &'a Value {
    let mut schema = schema;
    while let Some(r) = schema.get("$ref").and_then(Value::as_str) {
        schema = spec
            .pointer(r.trim_start_matches('#'))
            .unwrap_or_else(|| panic!("dangling $ref {r}"));
    }
    schema
}

/// Copies into `into` what `from` has that it lacks, recursing into
/// objects and into the single item of arrays. An object replaces a
/// scalar, since only an object has fields to check.
fn merge(into: &mut Value, from: Value) {
    if !into.is_object() && from.is_object() {
        *into = from;
        return;
    }
    match (into, from) {
        (Value::Object(into), Value::Object(from)) => {
            for (key, value) in from {
                match into.get_mut(&key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        into.insert(key, value);
                    }
                }
            }
        }
        (Value::Array(into), Value::Array(from)) => {
            if let (Some(into), Some(from)) =
                (into.first_mut(), from.into_iter().next())
            {
                merge(into, from);
            }
        }
        _ => {}
    }
}

/// A value with every documented property present. Unlike
/// [`representative_value`](super::validation::representative_value), the
/// branches of a `oneOf`/`anyOf`/`allOf` are merged into the schema's own
/// properties, so a field that only one branch has is still checked.
fn full_value(schema: &Value, spec: &Value, depth: usize) -> Value {
    let schema = resolve(schema, spec);
    if depth > 12 {
        return Value::Null;
    }
    if let Some(c) = schema.get("const") {
        return c.clone();
    }
    if let Some(first) = schema
        .get("enum")
        .and_then(Value::as_array)
        .and_then(|e| e.iter().find(|v| !v.is_null()))
    {
        return first.clone();
    }
    let mut value = own_value(schema, spec, depth);
    let branches = ["allOf", "oneOf", "anyOf"]
        .iter()
        .filter_map(|k| schema.get(*k).and_then(Value::as_array))
        .flatten()
        .map(|branch| full_value(branch, spec, depth + 1))
        .filter(|branch| !branch.is_null());
    for branch in branches {
        match value.as_mut() {
            None => value = Some(branch),
            // An object carries fields to check; prefer it to a scalar.
            Some(current) if !current.is_object() && branch.is_object() => {
                *current = branch
            }
            Some(current) => merge(current, branch),
        }
    }
    value.unwrap_or(Value::Null)
}

/// The value of the schema's own `type` and `properties`, without its
/// branches. `None` when it has neither, as a description-only branch.
fn own_value(schema: &Value, spec: &Value, depth: usize) -> Option<Value> {
    let kind = match schema.get("type") {
        Some(Value::Array(types)) => types
            .iter()
            .filter_map(Value::as_str)
            .find(|t| *t != "null"),
        Some(t) => t.as_str(),
        None if schema.get("properties").is_some() => Some("object"),
        None => None,
    }?;
    Some(match kind {
        "object" => {
            let mut fields = Map::new();
            let props = schema.get("properties").and_then(Value::as_object);
            for (name, prop) in props.into_iter().flatten() {
                fields.insert(name.clone(), full_value(prop, spec, depth + 1));
            }
            // A map (no named properties) gets one entry; a numeric key
            // also suits the maps keyed by status code.
            let extra = schema
                .get("additionalProperties")
                .and_then(Value::as_object)
                .filter(|extra| !extra.is_empty());
            if let (None, Some(extra)) = (props, extra) {
                let extra = Value::Object(extra.clone());
                fields
                    .insert("200".into(), full_value(&extra, spec, depth + 1));
            }
            Value::Object(fields)
        }
        "array" => schema
            .get("items")
            .map(|items| json!([full_value(items, spec, depth + 1)]))
            .unwrap_or(json!([])),
        "string" => match schema.get("format").and_then(Value::as_str) {
            Some("date-time") => json!("2026-01-01T00:00:00.000Z"),
            Some("date") => json!("2026-01-01"),
            // Valid base64 ("x"), which the file content decodes as.
            _ => json!("eA=="),
        },
        "integer" | "number" => json!(1),
        "boolean" => json!(true),
        "null" => return None,
        _ => Value::Null,
    })
}

/// Decodes `value` and adds each field it drops to `fields`.
type Decode = fn(&Value, &mut BTreeSet<String>) -> Result<(), String>;

fn decode<T: DeserializeOwned>(
    value: &Value,
    fields: &mut BTreeSet<String>,
) -> Result<(), String> {
    serde_ignored::deserialize::<_, _, T>(value, |field| {
        fields.insert(field.to_string());
    })
    .map(drop)
    .map_err(|e| e.to_string())
}

/// The response schema of `method path` at `pointer`, a path into the
/// value (`/response`), resolved through `properties`.
fn response_schema<'a>(
    spec: &'a Value,
    method: &str,
    path: &str,
    pointer: &str,
) -> Option<&'a Value> {
    let responses = &spec["paths"][path][method]["responses"];
    let reply = ["200", "201"]
        .iter()
        .map(|code| resolve(&responses[*code], spec))
        .find(|reply| !reply.is_null())?;
    let mut schema =
        resolve(&reply["content"]["application/json"]["schema"], spec);
    for key in pointer.split('/').filter(|key| !key.is_empty()) {
        schema = resolve(schema.get("properties")?.get(key)?, spec);
    }
    Some(schema)
}

/// One line per field the crate drops from `method path` at `pointer`.
///
/// The alternatives of a `oneOf` there are checked one at a time, since
/// the API sends one of them and the crate may read each differently; an
/// empty object has no fields and is skipped. Each value is tried with
/// `decoders` in order, the first that succeeds counting, and one that
/// none of them decodes is reported.
fn dropped_as(
    spec: &Value,
    method: &str,
    path: &str,
    pointer: &str,
    decoders: &[Decode],
) -> Vec<String> {
    let route = format!("{} {path}", method.to_uppercase());
    if spec["paths"][path][method]["responses"].is_null() {
        return vec![format!("{route}: no 2xx response in the spec")];
    }
    let Some(schema) = response_schema(spec, method, path, pointer) else {
        return vec![format!("{route}: no {pointer} in the response")];
    };
    let values: Vec<Value> =
        match schema.get("oneOf").and_then(Value::as_array) {
            Some(alternatives) => alternatives
                .iter()
                .map(|alternative| full_value(alternative, spec, 0))
                .filter(|value| !value.is_null() && *value != json!({}))
                .collect(),
            None => vec![full_value(schema, spec, 0)],
        };
    let mut fields = BTreeSet::new();
    let mut errors = BTreeSet::new();
    for value in &values {
        let mut first_error = None;
        let decoded = decoders.iter().any(|decoder| {
            let mut found = BTreeSet::new();
            let result = decoder(value, &mut found);
            fields.extend(found);
            result.map_err(|e| first_error.get_or_insert(e)).is_ok()
        });
        if !decoded {
            errors.extend(first_error);
        }
    }
    let errors = errors
        .into_iter()
        .map(|error| format!("{route}: does not decode: {error}"));
    let fields = fields
        .into_iter()
        .map(|field| format!("{route}: `{field}`"));
    errors.chain(fields).collect()
}

fn dropped<T: DeserializeOwned>(
    spec: &Value,
    method: &str,
    path: &str,
    pointer: &str,
) -> Vec<String> {
    dropped_as(spec, method, path, pointer, &[decode::<T>])
}

// The crate decodes these routes into private structs; these mirror them.

#[derive(Deserialize)]
struct Logs {
    #[allow(dead_code)]
    logs: String,
}

#[derive(Deserialize)]
struct InviteCode {
    #[allow(dead_code)]
    code: String,
}

#[derive(Deserialize)]
struct Certificate {
    #[allow(dead_code)]
    certificate: String,
}

// A certificate reset is read as no data, then fetched again.
#[derive(Deserialize)]
struct NewPassword {
    #[allow(dead_code)]
    password: String,
}

#[derive(Deserialize)]
struct Webhook {
    #[allow(dead_code)]
    webhook: String,
}

/// The envelope `link_github_app` unwraps.
#[derive(Deserialize)]
struct Linked {
    #[allow(dead_code)]
    repository: LinkedRepository,
}

/// `NetworkLogEntry` as the API sends it, grouped under `client`,
/// `request` and `response`.
#[derive(Deserialize, Serialize)]
#[allow(dead_code)]
struct NetworkLogWire {
    timestamp: String,
    client: NetworkLogClient,
    request: NetworkLogRequest,
    response: NetworkLogResponse,
}

#[derive(Deserialize, Serialize)]
#[allow(dead_code)]
struct NetworkLogClient {
    ip: Option<String>,
    country: Option<String>,
    location: Option<String>,
    asn: String,
    agent: Option<String>,
    category: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[allow(dead_code)]
struct NetworkLogRequest {
    mitigated: bool,
    method: String,
    host: String,
    path: String,
    query: Option<String>,
    protocol: String,
    referer: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[allow(dead_code)]
struct NetworkLogResponse {
    status: u16,
    #[serde(rename = "contentType")]
    content_type: Option<String>,
    cache: Option<String>,
}

/// The crate must still read the entries; the copy names what it drops.
fn decode_network_logs(
    value: &Value,
    fields: &mut BTreeSet<String>,
) -> Result<(), String> {
    serde_json::from_value::<Vec<NetworkLogEntry>>(value.clone())
        .map_err(|e| e.to_string())?;
    decode::<Vec<NetworkLogWire>>(value, fields)
}

#[tokio::test]
async fn report_response_fields_the_crate_does_not_read() {
    let spec = crate::fetch_full_spec().await;
    let s = &spec;
    let app = "/v2/apps/{appId}";
    let db = "/v2/databases/{databaseId}";
    let r = "/response";
    let lines: Vec<String> = [
        dropped::<ServiceStatus>(s, "get", "/v2/service/status", ""),
        dropped::<AccountInfo>(s, "get", "/v2/users/me", r),
        dropped::<Vec<Snapshot>>(s, "get", "/v2/users/snapshots", r),
        dropped::<UploadedApp>(s, "post", "/v2/apps", r),
        dropped::<Vec<AppDomain>>(s, "get", "/v2/apps/domains", r),
        dropped::<LoadBalancers>(s, "get", "/v2/apps/load-balancers", r),
        dropped::<Vec<RuntimeStatsListItem>>(s, "get", "/v2/apps/status", r),
        dropped::<AppInfo>(s, "get", app, r),
        dropped::<RuntimeStats>(s, "get", &format!("{app}/status"), r),
        dropped::<Vec<AppMetrics>>(s, "get", &format!("{app}/metrics"), r),
        dropped::<DeployIntegration>(
            s,
            "get",
            &format!("{app}/deployments/current"),
            r,
        ),
        // list_deploys reads the grouped history and the older flat one.
        dropped_as(
            s,
            "get",
            &format!("{app}/deployments"),
            r,
            &[decode::<Vec<Vec<Deploy>>>, decode::<Vec<Deploy>>],
        ),
        dropped::<Logs>(s, "get", &format!("{app}/logs"), r),
        dropped::<Webhook>(s, "post", &format!("{app}/deploy/webhook"), r),
        dropped::<Linked>(s, "post", &format!("{app}/deploy/github-app"), r),
        dropped::<FileContent>(s, "get", &format!("{app}/files/content"), r),
        dropped::<Vec<FileInfo>>(s, "get", &format!("{app}/files"), r),
        dropped::<Analytics>(s, "get", &format!("{app}/network/analytics"), r),
        dropped::<Vec<DnsRecord>>(s, "get", &format!("{app}/network/dns"), r),
        dropped::<NetworkErrors>(
            s,
            "get",
            &format!("{app}/network/errors"),
            r,
        ),
        dropped::<OutboundConnections>(
            s,
            "get",
            &format!("{app}/network/outbound"),
            r,
        ),
        dropped_as(
            s,
            "get",
            &format!("{app}/network/logs"),
            r,
            &[decode_network_logs],
        ),
        dropped::<NetworkPerformance>(
            s,
            "get",
            &format!("{app}/network/performance"),
            r,
        ),
        dropped::<Vec<Snapshot>>(s, "get", &format!("{app}/snapshots"), r),
        dropped::<SnapshotReference>(
            s,
            "post",
            &format!("{app}/snapshots"),
            r,
        ),
        dropped::<RestoreStatus>(
            s,
            "get",
            &format!("{app}/snapshots/restore"),
            r,
        ),
        dropped::<Database>(s, "post", "/v2/databases", r),
        dropped::<Vec<RuntimeStatsListItem>>(
            s,
            "get",
            "/v2/databases/status",
            r,
        ),
        dropped::<DatabaseInfo>(s, "get", db, r),
        dropped::<Certificate>(
            s,
            "get",
            &format!("{db}/credentials/certificate"),
            r,
        ),
        dropped::<NewPassword>(
            s,
            "post",
            &format!("{db}/credentials/reset"),
            r,
        ),
        dropped::<RuntimeStats>(s, "get", &format!("{db}/status"), r),
        dropped::<Vec<DatabaseMetrics>>(s, "get", &format!("{db}/metrics"), r),
        dropped::<Vec<Snapshot>>(s, "get", &format!("{db}/snapshots"), r),
        dropped::<SnapshotReference>(s, "post", &format!("{db}/snapshots"), r),
        dropped::<RestoreStatus>(
            s,
            "get",
            &format!("{db}/snapshots/restore"),
            r,
        ),
        dropped::<Vec<WorkspaceInfo>>(s, "get", "/v2/workspaces", r),
        dropped::<NewWorkspace>(s, "post", "/v2/workspaces", r),
        dropped::<UpdatedWorkspace>(s, "patch", "/v2/workspaces", r),
        dropped::<WorkspaceInfo>(s, "get", "/v2/workspaces/{workspaceId}", r),
        dropped::<InviteCode>(s, "get", "/v2/workspaces/members/code", r),
    ]
    .concat();

    for line in &lines {
        println!("{line}");
    }
    if let Some(path) = std::env::var_os("SQUARECLOUD_FIELD_REPORT") {
        let report: String =
            lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(&path, report)
            .unwrap_or_else(|e| panic!("failed to write {path:?}: {e}"));
    }
}

#[test]
fn full_value_merges_branches_deeply_into_own_properties() {
    let spec = json!({
        "components": { "schemas": {
            "A": { "type": "object", "properties": {
                "app": { "type": "object", "properties": { "id": { "type": "integer" } } }
            }}
        }}
    });
    let schema = json!({
        "type": "object",
        "properties": { "own": { "type": "boolean" } },
        "allOf": [{ "description": "wrapper" }],
        "oneOf": [
            { "$ref": "#/components/schemas/A" },
            { "type": "object", "properties": {
                "app": { "type": "object", "properties": {
                    "branch": { "type": ["string", "null"], "format": "date-time" }
                }},
                "m": { "type": "object", "additionalProperties": { "type": "boolean" } }
            }},
            { "type": "null" }
        ]
    });
    assert_eq!(
        full_value(&schema, &spec, 0),
        json!({
            "own": true,
            "app": { "id": 1, "branch": "2026-01-01T00:00:00.000Z" },
            "m": { "200": true }
        })
    );
}

#[test]
fn full_value_prefers_objects_and_skips_untyped_schemas() {
    let spec = json!({});
    let mixed = json!({ "oneOf": [{ "type": "string" }, { "type": "object", "properties": { "a": { "type": "integer" } } }] });
    assert_eq!(full_value(&mixed, &spec, 0), json!({ "a": 1 }));
    let only_scalars =
        json!({ "anyOf": [{ "type": "string" }, { "type": "integer" }] });
    assert_eq!(full_value(&only_scalars, &spec, 0), json!("eA=="));
    let lists = json!({ "allOf": [
        { "type": "array", "items": { "type": "object", "properties": { "a": { "type": "integer" } } } },
        { "type": "array", "items": { "type": "object", "properties": { "b": { "type": "boolean" } } } }
    ]});
    assert_eq!(full_value(&lists, &spec, 0), json!([{ "a": 1, "b": true }]));
    let untyped = json!({ "properties": { "d": { "type": "string", "format": "date" } } });
    assert_eq!(full_value(&untyped, &spec, 0), json!({ "d": "2026-01-01" }));
    assert_eq!(full_value(&json!({}), &spec, 0), Value::Null);
    assert_eq!(
        full_value(&json!({ "type": "file" }), &spec, 0),
        Value::Null
    );
    // Named properties win over a free-form map: no "200" entry.
    let both = json!({
        "type": "object",
        "properties": { "id": { "type": "string" } },
        "additionalProperties": { "type": "string" }
    });
    assert_eq!(full_value(&both, &spec, 0), json!({ "id": "eA==" }));
    let open = json!({ "type": "object", "additionalProperties": {} });
    assert_eq!(full_value(&open, &spec, 0), json!({}));
    let clash = json!({ "allOf": [
        { "type": "object", "properties": { "a": { "type": "string" }, "n": { "type": "integer" } } },
        { "type": "object", "properties": {
            "a": { "type": "object", "properties": { "b": { "type": "boolean" } } },
            "n": { "type": "boolean" }
        }}
    ]});
    assert_eq!(
        full_value(&clash, &spec, 0),
        json!({ "a": { "b": true }, "n": 1 })
    );
}

fn route(response: Value) -> Value {
    json!({ "paths": { "/x": { "get": { "responses": { "200": {
        "content": { "application/json": { "schema": {
            "type": "object",
            "properties": { "response": response }
        }}}
    }}}}}})
}

#[test]
fn dropped_names_ignored_fields_and_decode_errors() {
    let spec = route(json!({
        "type": "object",
        "properties": {
            "id": { "type": "string" },
            "extra": { "type": "integer" }
        }
    }));

    #[derive(Deserialize)]
    struct Id {
        #[allow(dead_code)]
        id: String,
    }
    #[derive(Deserialize)]
    struct Number {
        #[allow(dead_code)]
        id: u64,
    }

    assert_eq!(
        dropped::<Id>(&spec, "get", "/x", "/response"),
        ["GET /x: `extra`"]
    );
    let error = dropped::<Number>(&spec, "get", "/x", "/response");
    assert!(
        error[0].starts_with("GET /x: does not decode:"),
        "{error:?}"
    );
    assert_eq!(
        dropped::<Id>(&spec, "get", "/x", "/missing"),
        ["GET /x: no /missing in the response"]
    );
    assert_eq!(
        dropped::<Id>(&spec, "post", "/x", ""),
        ["POST /x: no 2xx response in the spec"]
    );
}

#[test]
fn dropped_checks_each_alternative_and_falls_back_on_decoders() {
    // The second alternative only decodes as a list; the first decoder
    // fails on it and the second one counts.
    let spec = route(json!({ "oneOf": [
        { "type": "object", "properties": { "id": { "type": "string" }, "a": { "type": "integer" } } },
        { "type": "array", "items": { "type": "object", "properties": {
            "id": { "type": "string" }, "b": { "type": "integer" }
        }}}
    ]}));

    #[derive(Deserialize)]
    struct Id {
        #[allow(dead_code)]
        id: String,
    }

    assert_eq!(
        dropped_as(
            &spec,
            "get",
            "/x",
            "/response",
            &[decode::<Id>, decode::<Vec<Id>>]
        ),
        ["GET /x: `0.b`", "GET /x: `a`"]
    );
    // The list alternative fails the only decoder and is reported; the
    // object one still names its field.
    let lines = dropped::<Id>(&spec, "get", "/x", "/response");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("GET /x: does not decode:"),
        "{lines:?}"
    );
    assert_eq!(lines[1], "GET /x: `a`");
    // An empty alternative carries no field and cannot hide a failure.
    let spec = route(json!({ "oneOf": [
        { "type": "object", "properties": { "id": { "type": "integer" } } },
        { "type": "object", "additionalProperties": false }
    ]}));
    let lines = dropped::<Id>(&spec, "get", "/x", "/response");
    assert!(
        lines[0].starts_with("GET /x: does not decode:"),
        "{lines:?}"
    );
}

#[test]
fn network_log_wire_matches_the_entry() {
    let value = json!([{
        "timestamp": "2026-01-01T00:00:00.000Z",
        "client": {
            "ip": "x", "country": "x", "location": "x", "asn": "x",
            "agent": "x", "category": "x"
        },
        "request": {
            "mitigated": true, "method": "x", "host": "x", "path": "x",
            "query": "x", "protocol": "x", "referer": "x", "tls": "x"
        },
        "response": { "status": 200, "contentType": "x", "cache": "x" }
    }]);
    let mut fields = BTreeSet::new();
    decode_network_logs(&value, &mut fields).expect("decodes");
    assert_eq!(fields.into_iter().collect::<Vec<_>>(), ["0.request.tls"]);

    // Every field of the entry is a leaf of the copy, and nothing more.
    let keys = |value: Value| -> BTreeSet<String> {
        value.as_object().expect("object").keys().cloned().collect()
    };
    let entry: Vec<NetworkLogEntry> =
        serde_json::from_value(value.clone()).expect("entry");
    let wire: Vec<NetworkLogWire> =
        serde_json::from_value(value).expect("wire");
    let wire = serde_json::to_value(&wire[0]).expect("wire");
    let mut leaves = BTreeSet::from(["timestamp".to_string()]);
    for group in ["client", "request", "response"] {
        leaves.extend(keys(wire[group].clone()));
    }
    let entry = serde_json::to_value(&entry[0]).expect("entry");
    assert_eq!(keys(entry), leaves);
    assert!(decode_network_logs(&json!({}), &mut BTreeSet::new()).is_err());
}
