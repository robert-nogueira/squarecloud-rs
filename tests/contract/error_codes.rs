//! Compares the error codes the OpenAPI spec documents for each route
//! with the route's error enum, in both directions.
//!
//! A code counts as documented for a route when a response example of
//! the route carries it, or when the route's or a response's description
//! names it in backticks and the spec's `ErrorCode` schema lists it.
//!
//! Each implemented route registers its enum through [`EndpointSpec`];
//! codes documented for routes the crate does not implement are reported
//! but do not fail the test.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;
use squarecloud::EndpointSpec;

const HTTP_METHODS: &[&str] = &["get", "post", "put", "patch", "delete"];

/// Codes earlier versions of the crate listed for a route, which the spec
/// does not document there: codes from older clusters, the codes most
/// routes answer (rate limit, internal error, access) and `APP_NOT_FOUND`
/// on the application routes. The route's
/// enum keeps them so a match written against them still compiles and
/// still matches; `route_error_enums_list_only_spec_codes` allows them.
const KEPT: &[(&str, &str, &str)] = &[
    ("POST", "/apps", "PERMISSION_DENIED"),
    ("POST", "/apps", "STORAGE_UPLOAD_FAILED"),
    ("POST", "/apps", "UPLOAD_BUSY"),
    ("POST", "/apps/{app_id}/commit", "UPLOAD_BUSY"),
    ("POST", "/apps/{app_id}/commit", "STORAGE_UPLOAD_FAILED"),
    ("POST", "/apps/{app_id}/envs", "READ_FAILED"),
    ("POST", "/apps/{app_id}/envs", "WRITE_FAILED"),
    ("PUT", "/apps/{app_id}/envs", "READ_FAILED"),
    ("PUT", "/apps/{app_id}/envs", "WRITE_FAILED"),
    ("DELETE", "/apps/{app_id}/envs", "READ_FAILED"),
    ("DELETE", "/apps/{app_id}/envs", "WRITE_FAILED"),
    ("PATCH", "/databases/{database_id}", "INSUFFICIENT_MEMORY"),
    ("PATCH", "/databases/{database_id}", "PERMISSION_DENIED"),
    ("PATCH", "/databases/{database_id}", "TWO_FACTOR_REQUIRED"),
    ("GET", "/users/me", "INVALID_ACCESS_TOKEN"),
    ("GET", "/users/me", "USER_NOT_FOUND"),
    ("GET", "/users/snapshots", "KEEP_CALM"),
    ("GET", "/users/snapshots", "PERMISSION_DENIED"),
    ("GET", "/users/snapshots", "TWO_FACTOR_REQUIRED"),
    ("GET", "/users/snapshots", "USER_NOT_FOUND"),
    ("GET", "/apps/{app_id}/metrics", "METRICS_NOT_SUPPORTED"),
    ("PUT", "/apps/{app_id}/files", "CANNOT_SET_SUBDOMAIN"),
    ("PUT", "/apps/{app_id}/files", "INTERNAL_SERVER_ERROR"),
    ("PUT", "/apps/{app_id}/files", "RATE_LIMITED"),
    ("GET", "/apps/{app_id}/deployments", "KEEP_CALM"),
    ("GET", "/apps/{app_id}/deployments/current", "KEEP_CALM"),
    (
        "POST",
        "/apps/{app_id}/deploy/github-app",
        "INTERNAL_SERVER_ERROR",
    ),
    (
        "POST",
        "/apps/{app_id}/deploy/github-app",
        "PERMISSION_DENIED",
    ),
    (
        "POST",
        "/apps/{app_id}/deploy/github-app",
        "TWO_FACTOR_REQUIRED",
    ),
    (
        "DELETE",
        "/apps/{app_id}/deploy/github-app",
        "PERMISSION_DENIED",
    ),
    (
        "DELETE",
        "/apps/{app_id}/deploy/github-app",
        "TWO_FACTOR_REQUIRED",
    ),
    ("GET", "/apps/{app_id}/files/content", "APP_NOT_FOUND"),
    ("GET", "/apps/{app_id}/files", "APP_NOT_FOUND"),
    ("GET", "/apps/{app_id}/files", "KEEP_CALM"),
    ("PATCH", "/apps/{app_id}/files", "KEEP_CALM"),
    ("DELETE", "/apps/{app_id}/files", "KEEP_CALM"),
    ("GET", "/apps/domains", "PERMISSION_DENIED"),
    ("GET", "/apps/domains", "TWO_FACTOR_REQUIRED"),
    ("GET", "/apps/load-balancers", "PERMISSION_DENIED"),
    ("GET", "/apps/load-balancers", "TWO_FACTOR_REQUIRED"),
    ("GET", "/apps/{app_id}", "KEEP_CALM"),
    ("DELETE", "/apps/{app_id}", "PERMISSION_DENIED"),
    ("DELETE", "/apps/{app_id}", "TWO_FACTOR_REQUIRED"),
    ("GET", "/apps/{app_id}/logs", "APP_NOT_FOUND"),
    ("GET", "/apps/{app_id}/realtime", "KEEP_CALM"),
    ("GET", "/apps/{app_id}/realtime", "RATE_LIMITED"),
    (
        "GET",
        "/apps/{app_id}/network/analytics",
        "INTERNAL_SERVER_ERROR",
    ),
    ("GET", "/apps/{app_id}/network/analytics", "KEEP_CALM"),
    (
        "POST",
        "/apps/{app_id}/network/purge_cache",
        "INTERNAL_SERVER_ERROR",
    ),
    (
        "GET",
        "/apps/{app_id}/network/outbound",
        "INTERNAL_SERVER_ERROR",
    ),
    (
        "GET",
        "/apps/{app_id}/network/logs",
        "INTERNAL_SERVER_ERROR",
    ),
    ("GET", "/apps/{app_id}/network/logs", "KEEP_CALM"),
    ("GET", "/apps/{app_id}/network/logs", "PERMISSION_DENIED"),
    (
        "GET",
        "/apps/{app_id}/network/errors",
        "INTERNAL_SERVER_ERROR",
    ),
    ("GET", "/apps/{app_id}/network/errors", "KEEP_CALM"),
    (
        "GET",
        "/apps/{app_id}/network/performance",
        "INTERNAL_SERVER_ERROR",
    ),
    ("GET", "/apps/{app_id}/network/performance", "KEEP_CALM"),
    (
        "GET",
        "/apps/{app_id}/network/performance",
        "PERMISSION_DENIED",
    ),
    ("GET", "/apps/{app_id}/snapshots", "KEEP_CALM"),
    ("POST", "/apps/{app_id}/snapshots", "RATE_LIMITED"),
    ("POST", "/apps/{app_id}/snapshots/restore", "RATE_LIMITED"),
    (
        "GET",
        "/databases/{database_id}/credentials/certificate",
        "KEEP_CALM",
    ),
    (
        "POST",
        "/databases/{database_id}/credentials/reset",
        "INTERNAL_SERVER_ERROR",
    ),
    ("POST", "/databases", "INTERNAL_SERVER_ERROR"),
    ("POST", "/databases", "PERMISSION_DENIED"),
    ("POST", "/databases", "TWO_FACTOR_REQUIRED"),
    ("GET", "/databases/{database_id}", "KEEP_CALM"),
    ("DELETE", "/databases/{database_id}", "PERMISSION_DENIED"),
    ("DELETE", "/databases/{database_id}", "TWO_FACTOR_REQUIRED"),
    ("GET", "/databases/{database_id}/snapshots", "KEEP_CALM"),
    ("POST", "/databases/{database_id}/snapshots", "RATE_LIMITED"),
    (
        "POST",
        "/databases/{database_id}/snapshots/restore",
        "RATE_LIMITED",
    ),
    ("POST", "/workspaces/applications", "TWO_FACTOR_REQUIRED"),
    ("DELETE", "/workspaces/applications", "TWO_FACTOR_REQUIRED"),
    ("POST", "/workspaces/databases", "TWO_FACTOR_REQUIRED"),
    ("DELETE", "/workspaces/databases", "TWO_FACTOR_REQUIRED"),
    ("GET", "/workspaces/members/code", "TWO_FACTOR_REQUIRED"),
    ("POST", "/workspaces/members", "TWO_FACTOR_REQUIRED"),
    ("DELETE", "/workspaces/members", "TWO_FACTOR_REQUIRED"),
    ("GET", "/workspaces", "TWO_FACTOR_REQUIRED"),
    ("POST", "/workspaces", "TWO_FACTOR_REQUIRED"),
    ("DELETE", "/workspaces", "TWO_FACTOR_REQUIRED"),
    ("DELETE", "/workspaces/leave", "TWO_FACTOR_REQUIRED"),
];

/// An error code found in the spec, with the route and status it was
/// documented under.
struct DocumentedCode {
    method: String,
    path: String,
    status: String,
    code: String,
}

/// Key shared by spec routes and [`EndpointSpec`] registrations: the
/// lowercase method plus the normalized path. Crate paths lack the
/// `/v2` prefix, so callers on that side must prepend it.
fn route_key(method: &str, versioned_path: &str) -> (String, String) {
    (method.to_owned(), crate::normalize(versioned_path))
}

/// Returns the error code of one response example, or `None` when the
/// example is not an error envelope (`"status": "error"`).
fn error_code_of(example: &Value) -> Option<String> {
    if example["status"] != "error" {
        return None;
    }
    example["code"].as_str().map(str::to_owned)
}

/// Resolves a response that is a `$ref` into the shared component it
/// points to (`#/components/responses/Name`); returns the response
/// itself when it is inline.
fn resolve<'a>(spec: &'a Value, response: &'a Value) -> &'a Value {
    match response["$ref"].as_str() {
        Some(reference) => {
            let name =
                reference.rsplit('/').next().expect("$ref is never empty");
            &spec["components"]["responses"][name]
        }
        None => response,
    }
}

/// Every code of the spec's `ErrorCode` schema.
fn spec_error_codes(spec: &Value) -> BTreeSet<String> {
    spec["components"]["schemas"]["ErrorCode"]["enum"]
        .as_array()
        .expect("the spec has an ErrorCode enum")
        .iter()
        .filter_map(|code| code.as_str().map(str::to_owned))
        .collect()
}

/// The codes of `known` that `text` names in backticks.
fn codes_in_text(text: &str, known: &BTreeSet<String>) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|word| known.contains(*word))
        .map(str::to_owned)
        .collect()
}

/// Walks every path/method/status of the spec and collects the error
/// codes documented in `example` (single) and `examples` (named) blocks
/// and in the descriptions, resolving shared `$ref` responses to their
/// components.
fn documented_error_codes(spec: &Value) -> Vec<DocumentedCode> {
    let mut found = Vec::new();
    let known = spec_error_codes(spec);
    let Some(paths) = spec["paths"].as_object() else {
        return found;
    };
    for (path, item) in paths {
        for method in HTTP_METHODS {
            let description =
                item[method]["description"].as_str().unwrap_or_default();
            for code in codes_in_text(description, &known) {
                found.push(DocumentedCode {
                    method: method.to_string(),
                    path: path.clone(),
                    status: "description".to_owned(),
                    code,
                });
            }
            let responses = &item[method]["responses"];
            let Some(responses) = responses.as_object() else {
                continue;
            };
            for (status, response) in responses {
                let response = resolve(spec, response);
                let description =
                    response["description"].as_str().unwrap_or_default();
                for code in codes_in_text(description, &known) {
                    found.push(DocumentedCode {
                        method: method.to_string(),
                        path: path.clone(),
                        status: status.clone(),
                        code,
                    });
                }
                let json = &response["content"]["application/json"];
                let single = json.get("example").into_iter();
                let named = json["examples"]
                    .as_object()
                    .into_iter()
                    .flat_map(|m| m.values())
                    .map(|entry| &entry["value"]);
                for code in single.chain(named).filter_map(error_code_of) {
                    found.push(DocumentedCode {
                        method: method.to_string(),
                        path: path.clone(),
                        status: status.clone(),
                        code,
                    });
                }
            }
        }
    }
    found
}

#[tokio::test]
async fn all_spec_error_codes_are_catalogued() {
    let spec = crate::fetch_full_spec().await;

    let implemented: HashMap<(String, String), &'static EndpointSpec> =
        inventory::iter::<EndpointSpec>()
            .map(|spec| {
                (
                    route_key(
                        &spec.method.as_str().to_ascii_lowercase(),
                        &format!("/v2{}", spec.path),
                    ),
                    spec,
                )
            })
            .collect();

    let mut violations = BTreeSet::new();
    let mut unimplemented_routes = BTreeSet::new();

    for entry in documented_error_codes(&spec) {
        let route = format!("{} {}", entry.method.to_uppercase(), entry.path);
        match implemented.get(&route_key(&entry.method, &entry.path)) {
            None => {
                unimplemented_routes.insert(route);
            }
            Some(spec) if !(spec.known_code)(&entry.code) => {
                violations.insert(format!(
                    "{route} ({}): {} not catalogued in {}",
                    entry.status, entry.code, spec.domain
                ));
            }
            Some(_) => {}
        }
    }

    if !unimplemented_routes.is_empty() {
        eprintln!(
            "note: spec documents error codes for {} route(s) the crate \
             does not implement:\n  {}",
            unimplemented_routes.len(),
            unimplemented_routes
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n  ")
        );
    }

    assert!(
        violations.is_empty(),
        "{} uncatalogued error code(s):\n  {}",
        violations.len(),
        violations.iter().cloned().collect::<Vec<_>>().join("\n  ")
    );
}

/// The other direction: every code a route's enum lists must be one the
/// spec documents for that route, so a code the spec drops (or one listed
/// by mistake) shows up here. The enum's `CODES` list is what is
/// compared, so a variant left out of it is caught too, as long as the
/// spec's `ErrorCode` schema has its code.
#[tokio::test]
async fn route_error_enums_list_only_spec_codes() {
    let spec = crate::fetch_full_spec().await;

    let mut documented: HashMap<(String, String), BTreeSet<String>> =
        HashMap::new();
    for entry in documented_error_codes(&spec) {
        documented
            .entry(route_key(&entry.method, &entry.path))
            .or_default()
            .insert(entry.code);
    }
    let every_code = spec_error_codes(&spec);

    let mut checked = 0;
    let mut violations = BTreeSet::new();
    for route in inventory::iter::<EndpointSpec>() {
        checked += 1;
        let method = route.method.as_str();
        let key = route_key(
            &method.to_ascii_lowercase(),
            &format!("/v2{}", route.path),
        );
        let codes = documented.get(&key);
        for code in &every_code {
            if (route.known_code)(code)
                && !route.codes.contains(&code.as_str())
            {
                violations.insert(format!(
                    "{method} {}: {} has a variant for {code} that its code \
                     list leaves out",
                    route.path, route.domain
                ));
            }
        }
        for code in route.codes {
            let kept = KEPT.contains(&(method, route.path, *code));
            if !kept && !codes.is_some_and(|codes| codes.contains(*code)) {
                violations.insert(format!(
                    "{method} {}: {} lists {code}, which the spec does not \
                     document for this route",
                    route.path, route.domain
                ));
            }
        }
    }

    for (method, path, code) in KEPT {
        let listed = inventory::iter::<EndpointSpec>().any(|route| {
            route.method.as_str() == *method
                && route.path == *path
                && route.codes.contains(code)
        });
        if !listed {
            violations.insert(format!(
                "{method} {path}: {code} is kept but its enum does not list it"
            ));
        }
    }

    assert!(checked > 0, "no route is registered");
    assert!(
        violations.is_empty(),
        "{} code(s) not documented for their route:\n  {}",
        violations.len(),
        violations.iter().cloned().collect::<Vec<_>>().join("\n  ")
    );
}
