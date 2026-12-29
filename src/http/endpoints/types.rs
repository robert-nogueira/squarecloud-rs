use std::borrow::Cow;

use reqwest::{Method, multipart::Form};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::errors::ServiceErrorCode;

/// One API route. Each route is a struct holding what the request needs;
/// [`Client::send`](crate::Client) turns it into a request and decodes the
/// reply into `Result<Data, ApiError<Error>>`.
pub(crate) trait Endpoint {
    /// The `response` of a success envelope.
    type Data: DeserializeOwned;
    /// The error-code enum the route's errors decode into.
    type Error: ServiceErrorCode;

    const METHOD: Method;
    /// Path template under the base URL, as the contract tests compare it
    /// with the spec, e.g. `/apps/{app_id}/envs`.
    #[cfg_attr(not(feature = "__test-utils"), allow(dead_code))]
    const PATH: &'static str;

    /// [`PATH`](Self::PATH) with this request's values filled in.
    fn path(&self) -> String;

    /// Query parameters, in the order they are sent; values are
    /// percent-encoded when the URL is built.
    fn query(&self) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    fn body(self) -> Body
    where
        Self: Sized,
    {
        Body::None
    }

    fn base(&self) -> Base {
        Base::Api
    }
}

/// What a request carries.
pub(crate) enum Body {
    None,
    Json(Value),
    Bytes {
        content_type: &'static str,
        bytes: Cow<'static, [u8]>,
    },
    Multipart(Form),
}

/// Which of the client's base URLs a route is under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Base {
    Api,
    Blob,
}

/// The URL of `endpoint` under `base_url`: its path, then its query.
pub(crate) fn url_of<E: Endpoint>(endpoint: &E, base_url: &str) -> String {
    let mut url = format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        endpoint.path().trim_start_matches('/')
    );
    let query = endpoint.query();
    if !query.is_empty() {
        let pairs: Vec<String> = query
            .iter()
            .map(|(name, value)| {
                format!("{name}={}", encode_query_value(value))
            })
            .collect();
        url.push('?');
        url.push_str(&pairs.join("&"));
    }
    url
}

/// A (method, path-template) pair used by contract tests to verify that an
/// implemented endpoint exists in the live OpenAPI spec, plus the
/// error-code domain the route belongs to.
///
/// Only available with the internal `__test-utils` feature; not part of
/// the public API.
#[cfg(feature = "__test-utils")]
#[doc(hidden)]
pub struct EndpointSpec {
    /// HTTP method of the route.
    pub method: Method,
    /// Path template relative to the API base URL (crate parameter style,
    /// e.g. `/apps/{app_id}/envs`).
    pub path: &'static str,
    /// Name of the error-code enum the route answers with.
    pub domain: &'static str,
    /// Returns `true` when the given wire code is catalogued in this
    /// route's domain enum (see
    /// [`code_is_known`](crate::errors::code_is_known)).
    pub known_code: fn(&str) -> bool,
    /// The wire codes the route's error enum lists, compared with the
    /// codes the spec documents for the route.
    pub codes: &'static [&'static str],
}

#[cfg(feature = "__test-utils")]
impl EndpointSpec {
    /// The registration of `E`, read from its constants and error type.
    pub(crate) const fn of<E: Endpoint>() -> Self {
        Self {
            method: E::METHOD,
            path: E::PATH,
            domain: <E::Error as ServiceErrorCode>::NAME,
            known_code: crate::errors::code_is_known::<E::Error>,
            codes: <E::Error as ServiceErrorCode>::CODES,
        }
    }
}

#[cfg(feature = "__test-utils")]
inventory::collect!(EndpointSpec);

/// Percent-encodes a query value. Unreserved characters, `/` and `:` are
/// kept, so ids, prefixes and timestamps stay readable; JSON, spaces, `&`,
/// `#`, `+` and `=` are encoded.
fn encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'.'
            | b'_'
            | b'~'
            | b'/'
            | b':' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use reqwest::Method;

    use super::{Endpoint, url_of};
    use crate::errors::GetAppError;

    struct Sample {
        query: Vec<(&'static str, String)>,
    }

    impl Endpoint for Sample {
        type Data = ();
        type Error = GetAppError;
        const METHOD: Method = Method::GET;
        const PATH: &'static str = "/apps/{app_id}/files/{name}";

        fn path(&self) -> String {
            "/apps/app-1/files/index.js".to_owned()
        }

        fn query(&self) -> Vec<(&'static str, String)> {
            self.query.clone()
        }
    }

    fn url(query: &[(&'static str, &str)]) -> String {
        let query = query.iter().map(|(k, v)| (*k, (*v).to_owned())).collect();
        url_of(&Sample { query }, "https://api.test/v2/")
    }

    #[test]
    fn query_values_are_percent_encoded() {
        assert_eq!(
            url(&[
                ("id", "pub/1/a_b-c.d~e:f"),
                ("meta", r#"{"k":"v w"}"#),
                ("cc", "max-age=60&x#y+z"),
                ("name", "café"),
            ]),
            "https://api.test/v2/apps/app-1/files/index.js\
             ?id=pub/1/a_b-c.d~e:f&meta=%7B%22k%22:%22v%20w%22%7D\
             &cc=max-age%3D60%26x%23y%2Bz&name=caf%C3%A9"
        );
    }

    #[test]
    fn queries_follow_the_path_in_order() {
        assert_eq!(
            url(&[("page", "1"), ("limit", "20")]),
            "https://api.test/v2/apps/app-1/files/index.js?page=1&limit=20"
        );
    }

    #[test]
    fn no_query_leaves_the_path_alone() {
        assert_eq!(url(&[]), "https://api.test/v2/apps/app-1/files/index.js");
    }
}
