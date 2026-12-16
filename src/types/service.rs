use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The operational status of the SquareCloud platform.
///
/// Returned by
/// [`Client::service_status`](crate::Client::service_status).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceStatus {
    /// The overall state: `"online"`, `"maintenance"`, `"degraded"` or
    /// `"unknown"`. `"unknown"` means the check itself could not run; it
    /// is not evidence of an outage.
    pub status: String,
    /// A human-readable description of the current platform state.
    pub message: String,
    /// When the status was last checked.
    #[serde(default)]
    pub checked_at: Option<DateTime<Utc>>,
    /// Whether the status is older than it should be, because the last
    /// check could not refresh it.
    #[serde(default)]
    pub stale: bool,
    /// Platform components that are not fully operational.
    #[serde(default)]
    pub components: Vec<ServiceComponent>,
    /// SquareCloud's own services, keyed by service. The API sends them
    /// ordered by blast radius; this map does not keep that order.
    #[serde(default)]
    pub services: HashMap<String, ServiceHealth>,
    /// Third-party providers the platform relies on, keyed by provider.
    /// The API sends them ordered by blast radius; this map does not keep
    /// that order.
    #[serde(default)]
    pub dependencies: HashMap<String, ServiceHealth>,
    /// Open incidents and scheduled maintenance.
    #[serde(default)]
    pub incidents: Vec<ServiceIncident>,
}

/// The state of a component, service or incident in a [`ServiceStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum HealthState {
    /// Working normally.
    Operational,
    /// Working with reduced performance or partial failures.
    Degraded,
    /// Not working.
    Outage,
    /// Down for scheduled maintenance.
    Maintenance,
    /// Not known, either as reported by the API or because this client
    /// does not recognise the value yet.
    #[serde(other)]
    Unknown,
}

/// A platform component listed in [`ServiceStatus::components`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceComponent {
    /// The component's name.
    pub name: String,
    /// The component's state.
    pub status: HealthState,
}

/// A service or dependency in [`ServiceStatus::services`] or
/// [`ServiceStatus::dependencies`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceHealth {
    /// The service's display name.
    pub name: String,
    /// The service's state.
    pub status: HealthState,
    /// What is wrong and what it affects. Present only when the service is
    /// not operational.
    #[serde(default)]
    pub summary: Option<String>,
    /// How many of the service's incidents are still open.
    #[serde(default)]
    pub unresolved_incidents: Option<u64>,
    /// How many of the service's components are degraded.
    #[serde(default)]
    pub degraded_components: Option<u64>,
    /// Response times of the service's API, when it is measured.
    #[serde(default)]
    pub api_latency: Option<ApiLatency>,
}

/// Response times of a service's API, in [`ServiceHealth::api_latency`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiLatency {
    /// The most recent response time, in milliseconds.
    #[serde(default)]
    pub recent_ms: Option<f64>,
    /// The mean response time over the last day, in milliseconds.
    #[serde(default)]
    pub day_mean_ms: Option<f64>,
    /// Whether the recent response time is above normal.
    #[serde(default)]
    pub elevated: Option<bool>,
}

/// Whether an entry in [`ServiceStatus::incidents`] is an incident or a
/// scheduled maintenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum IncidentKind {
    /// Unplanned trouble.
    Incident,
    /// Planned work.
    Maintenance,
    /// A kind this client does not recognise yet.
    #[serde(other)]
    Unknown,
}

/// An open incident or scheduled maintenance in
/// [`ServiceStatus::incidents`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceIncident {
    /// Whether this is an incident or a maintenance.
    #[serde(rename = "type")]
    pub kind: IncidentKind,
    /// The incident's title.
    pub title: String,
    /// The state of what the incident affects.
    pub status: HealthState,
    /// When the incident started.
    pub started_at: DateTime<Utc>,
    /// When a maintenance is expected to end. `None` when no end was
    /// announced.
    #[serde(default)]
    pub ends_at: Option<DateTime<Utc>>,
    /// Names of the affected components.
    #[serde(default)]
    pub affected: Vec<String>,
    /// The latest update, as written on the status page (may use
    /// Markdown).
    #[serde(default)]
    pub update: Option<String>,
    /// When the latest update was posted.
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}
