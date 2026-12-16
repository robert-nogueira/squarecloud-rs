use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{http::Client, resources::DatabaseResource};

/// A single historical resource-usage sample for a database.
///
/// Returned as part of a [`Vec`] by
/// [`DatabaseResource::metrics`](crate::resources::DatabaseResource::metrics).
/// A field the API leaves out of a sample reads as 0, or the Unix epoch
/// for `date`.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DatabaseMetrics {
    /// The UTC timestamp this sample covers.
    pub date: Timestamp,
    /// CPU usage as a percentage at this point in time.
    pub cpu: f32,
    /// RAM usage as a percentage at this point in time.
    pub ram: f32,
    /// Network byte counts as `[bytes_in, bytes_out]`.
    #[serde(default, deserialize_with = "super::lenient::pair")]
    pub net: [u64; 2],
    /// Disk I/O as `[bytes_read, bytes_written]`, counted since the
    /// database started: the difference between two samples is the I/O of
    /// that interval, and a lower total means it restarted. `None` on a
    /// sample without a reading.
    #[serde(default, deserialize_with = "super::lenient::optional_pair")]
    pub disk: Option<[u64; 2]>,
    /// Disk space in use, in bytes. `None` on a sample without a reading.
    pub storage: Option<u64>,
    /// The hour's peak CPU usage, as a percentage. Sent only with
    /// [`MetricsRange::Week`](super::MetricsRange::Week), where `cpu` is the
    /// hour's average.
    pub cpu_max: Option<f32>,
    /// The hour's peak RAM consumption, in megabytes. Sent only with
    /// [`MetricsRange::Week`](super::MetricsRange::Week), where `ram` is the
    /// hour's average.
    pub ram_max: Option<f32>,
}

/// The type of managed database engine to provision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DatabaseType {
    /// Redis in-memory data store.
    Redis,
    /// PostgreSQL relational database.
    Postgres,
    /// MongoDB document database.
    Mongo,
    /// MySQL relational database.
    Mysql,
}

/// Static metadata for a SquareCloud managed database.
///
/// Returned by
/// [`DatabaseResource::info`](crate::resources::DatabaseResource::info).
/// To obtain a [`DatabaseResource`] handle from an existing value, use
/// [`Client::database`](crate::Client::database) with the `id` field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatabaseInfo {
    /// The database's unique identifier.
    pub id: String,
    /// The user-defined name of the database.
    pub name: String,
    /// The owner account's unique identifier.
    pub owner: String,
    /// The data-centre cluster the database is hosted on.
    pub cluster: String,
    /// RAM allocation in megabytes.
    pub ram: u32,
    /// The database engine type (e.g. `"mongodb"`, `"postgresql"`).
    #[serde(rename = "type")]
    pub db_type: String,
    /// The network port the database listens on. `None` when the API omits
    /// it, as it does for a workspace member whose role doesn't include it.
    #[serde(default)]
    pub port: Option<u16>,
    /// The UTC timestamp when the database was created.
    pub created_at: Timestamp,
}

/// Condensed database metadata as returned inside the `me` response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DatabaseSummary {
    /// The database's unique identifier.
    pub id: String,
    /// The user-defined name of the database.
    pub name: String,
    /// RAM allocation in megabytes.
    pub ram: u32,
    /// The database engine type (e.g. `"mongodb"`, `"redis"`).
    #[serde(rename = "type")]
    pub db_type: String,
    /// The data-centre cluster the database is hosted on.
    pub cluster: String,
    /// The UTC timestamp when the database was created.
    pub created_at: Timestamp,
}

/// Full details for a provisioned database.
///
/// Returned by
/// [`Client::create_database`](crate::Client::create_database). To
/// obtain a [`DatabaseResource`] handle from this value, call
/// [`into_resource`](Database::into_resource).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Database {
    /// The database's unique identifier.
    pub id: String,
    /// The human-readable name given at creation time.
    pub name: String,
    /// RAM allocation in megabytes.
    pub memory: u32,
    /// CPU allocation in abstract units.
    pub cpu: f32,
    /// The database engine type (e.g. `"redis"`, `"postgres"`).
    #[serde(rename = "type")]
    pub db_type: String,
    /// The current database password.
    pub password: String,
    /// The TLS file for client connections, base64-encoded: a PEM holding
    /// the private key followed by the certificate. `None` when the API
    /// could not produce it at creation; fetch it later with
    /// [`DatabaseResource::certificate`](crate::resources::DatabaseResource::certificate).
    pub certificate: Option<String>,
    /// The full connection URL including credentials.
    pub connection_url: String,
    /// The cluster the database was created on.
    pub cluster: String,
}

/// Selects which credential to regenerate when calling
/// [`DatabaseResource::redefine_credential`](crate::resources::DatabaseResource::redefine_credential).
pub enum CredentialType {
    /// Regenerate the TLS client certificate.
    Certificate,
    /// Generate a new password.
    Password,
}

impl CredentialType {
    /// Returns the wire string for this credential type (`"certificate"` or `"password"`).
    pub fn as_str(&self) -> &str {
        match self {
            CredentialType::Certificate => "certificate",
            CredentialType::Password => "password",
        }
    }
}

/// A resolved credential value.
pub struct Credential {
    /// The type of credential that was rotated.
    pub credential_type: CredentialType,
    /// The new credential value (password string or PEM certificate).
    pub value: String,
}

impl Database {
    /// Converts this value into a [`DatabaseResource`] handle bound to `api`.
    pub fn into_resource(&self, api: Client) -> DatabaseResource {
        DatabaseResource::new(api, &self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::Database;
    use crate::http::Client;

    #[test]
    fn into_resource_binds_correct_id() {
        let db = Database {
            id: "db-abc".to_string(),
            name: "test".to_string(),
            memory: 512,
            cpu: 1.0,
            db_type: "postgres".to_string(),
            password: "pass".to_string(),
            certificate: Some("cert".to_string()),
            connection_url: "postgres://localhost/test".to_string(),
            cluster: "us-east".to_string(),
        };
        let resource = db.into_resource(Client::new("test"));
        assert_eq!(resource.id, "db-abc");
    }
}
