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
}
