use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// How a deployment was triggered.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DeploySource {
    /// Triggered by a Git webhook or GitHub App push.
    Git,
    /// Triggered by a manual ZIP upload.
    Upload,
    /// A source this client does not recognise yet.
    #[serde(other)]
    Unknown,
}

/// Files changed in a `commit`-state deployment event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeployFiles {
    /// Files added in this deploy.
    pub added: Vec<String>,
    /// Files removed in this deploy.
    pub removed: Vec<String>,
    /// Files modified in this deploy.
    pub modified: Vec<String>,
}

/// Metadata for a single deployment event.
///
/// Returned as part of the list from
/// [`AppResource::list_deploys`](crate::resources::AppResource::list_deploys),
/// and by the deprecated
/// [`AppResource::current_deploy`](crate::resources::AppResource::current_deploy).
///
/// All fields except `branch` and `files` may be absent depending on the
/// endpoint and deployment state.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Deploy {
    /// The deployment's unique identifier.
    pub id: Option<String>,
    /// The deployment lifecycle stage.
    pub state: Option<String>,
    /// The UTC timestamp when this deployment was recorded.
    pub date: Option<Timestamp>,
    /// How the deployment was triggered.
    pub source: Option<DeploySource>,
    /// The Git branch checked out. Present only on `clone`-state events.
    pub branch: Option<String>,
    /// Files changed. Present only on `commit`-state events.
    pub files: Option<DeployFiles>,
    /// Why the deploy failed (e.g. `"CLONE_FAILED"`). Present only on
    /// `error`-state events.
    #[serde(default)]
    pub code: Option<String>,
    /// The failure details. Present on some `error`-state events.
    #[serde(default)]
    pub message: Option<String>,
}

/// The deployment history as the API sends it: one list of events per
/// deployment. A flat list of events, the shape earlier releases expected,
/// is accepted too.
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum DeployHistory {
    Grouped(Vec<Vec<Deploy>>),
    Flat(Vec<Deploy>),
}

impl DeployHistory {
    /// Every event, most recent first. The API lists each deployment's
    /// events oldest first; events without a date go last.
    pub(crate) fn into_events(self) -> Vec<Deploy> {
        let mut events = match self {
            Self::Grouped(deploys) => deploys.into_iter().flatten().collect(),
            Self::Flat(events) => events,
        };
        events.sort_by_key(|event| std::cmp::Reverse(event.date));
        events
    }
}

/// The GitHub App repository linked to an application.
///
/// Part of [`DeployIntegration`]. Each field is `None` when the API does not
/// know it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GithubAppLink {
    /// The repository's GitHub ID.
    pub id: Option<u64>,
    /// The repository's full name (e.g. `"octocat/hello-world"`).
    pub name: Option<String>,
    /// The branch that deploys.
    pub branch: Option<String>,
}

/// How an application deploys from Git.
///
/// Returned by
/// [`AppResource::deploy_integration`](crate::resources::AppResource::deploy_integration).
/// Both fields are `None` when no integration is set up.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeployIntegration {
    /// The linked GitHub App repository, if any.
    #[serde(default, deserialize_with = "linked_app")]
    pub app: Option<GithubAppLink>,
    /// The deploy webhook URL, if one is set.
    pub webhook: Option<String>,
}

/// The API sends `app` with every field `null` when no repository is
/// linked; that reads as `None`.
fn linked_app<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<GithubAppLink>, D::Error> {
    Ok(Option::<GithubAppLink>::deserialize(d)?.filter(|app| {
        app.id.is_some() || app.name.is_some() || app.branch.is_some()
    }))
}

/// The repository linked through the Square Cloud GitHub App.
///
/// Returned by
/// [`AppResource::link_github_app`](crate::resources::AppResource::link_github_app).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkedRepository {
    /// GitHub's numeric repository id.
    pub id: u64,
    /// The canonical `owner/name`, as GitHub reports it, whatever case or
    /// form was sent.
    pub full_name: String,
    /// The linked branch.
    pub branch: String,
}
