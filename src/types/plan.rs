use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Memory quota details for an account plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlanMemory {
    /// Total RAM limit granted by the plan, in megabytes.
    pub limit: u64,
    /// RAM still available for new allocations, in megabytes.
    pub available: u64,
    /// RAM currently consumed by running resources, in megabytes.
    pub used: u64,
}

/// The active subscription plan for an account.
///
/// Included in [`AccountInfo`](crate::types::AccountInfo).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Plan {
    /// The plan's human-readable name (e.g. `"Starter"`, `"Pro"`).
    pub name: String,
    /// Memory quota details for this plan.
    pub memory: PlanMemory,
    /// The UTC timestamp when the plan expires or renews (`null` for free
    /// plans or plans without an explicit expiry).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "jiff::fmt::serde::timestamp::millisecond::optional"
    )]
    pub duration: Option<Timestamp>,
    /// The plan's due day (1 to 31, Brasília time): each period ends on
    /// this day, or on the last day of a month that does not have it.
    /// `None` on plans that have not renewed since the API introduced it;
    /// the day of [`duration`](Self::duration) applies to those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_day: Option<u8>,
}
