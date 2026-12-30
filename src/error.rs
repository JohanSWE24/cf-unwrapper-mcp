use rmcp::model::CallToolResult;
use serde_json::{json, Value};
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Walk(#[from] walkdir::Error),
    #[error(transparent)]
    Task(#[from] tokio::task::JoinError),
}
pub(crate) type Result<T = Value> = std::result::Result<T, Error>;
pub(crate) fn bad(s: &str) -> Error {
    Error::Invalid(s.into())
}
pub(crate) fn response(r: Result) -> CallToolResult {
    match r {
        Ok(mut v) => {
            v["status"] = json!("ok");
            CallToolResult::structured(v)
        }
        Err(e) => {
            CallToolResult::structured_error(json!({"status":"error","message":e.to_string()}))
        }
    }
}
