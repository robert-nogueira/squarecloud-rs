use serde::{Deserialize, Serialize};

/// The type of a DNS resource record required for custom-domain
/// verification.
///
/// The endpoint that returns [`DnsRecord`] produces these two kinds today:
/// `txt` for ownership and SSL validation, `cname` for the routing record
/// pointing at `cname.squareweb.app`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DnsRecordType {
    /// Text record, used for ownership and SSL validation challenges.
    Txt,
    /// Canonical name record, used for routing traffic to SquareCloud.
    Cname,
    /// A record type this client does not recognise yet.
    #[serde(other)]
    Unknown,
}

/// A DNS record the caller must configure at their domain registrar.
///
/// Returned by
/// [`AppResource::dns_records`](crate::resources::AppResource::dns_records).
/// One entry among the (typically two or three) records required for
/// custom-domain verification to succeed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DnsRecord {
    /// The record type.
    #[serde(rename = "type")]
    pub record_type: DnsRecordType,
    /// The record name to set at the DNS provider.
    pub name: String,
    /// The record value. For `cname` records, this is always
    /// `"cname.squareweb.app"`.
    pub value: String,
    /// The edge provider's validation state (e.g. `"pending"`,
    /// `"pending_validation"`, `"active"`).
    pub status: String,
    /// Why validation has not passed, as reported by the edge provider (in
    /// English, up to three messages). Empty once the record is active or
    /// when the provider gave no reason.
    #[serde(default)]
    pub errors: Vec<String>,
    /// What public DNS holds for a `txt` record that is not active yet.
    /// `None` when the record is active or DNS could not be read.
    #[serde(default)]
    pub observed: Option<DnsObservation>,
    /// Whether this is the `_acme-challenge` `cname` that can replace
    /// every SSL `txt` record. Create one or the other, never both.
    #[serde(default)]
    pub fallback: bool,
    /// Whether this SSL `txt` record is needed only if the owner's own
    /// proxy stops serving HTTPS for the domain. See
    /// [`proxied`](Self::proxied).
    #[serde(default)]
    pub optional: bool,
    /// Whether the domain reaches SquareCloud through a proxy of the
    /// owner's own (such as Cloudflare's) that already serves HTTPS. Set
    /// only on the traffic `cname`.
    #[serde(default)]
    pub proxied: bool,
}

/// What public DNS holds for a pending `txt` record, in
/// [`DnsRecord::observed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DnsObservation {
    /// The value is published; the edge validates it within minutes.
    Match,
    /// The name holds another value, usually an old token: replace it.
    Mismatch,
    /// Nothing is published under that name yet.
    Absent,
    /// A value this client does not recognise yet.
    #[serde(other)]
    Unknown,
}
