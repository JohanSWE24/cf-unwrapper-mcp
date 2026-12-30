use super::*;
pub(crate) fn cleanup(s: &State, a: CleanupArgs) -> Result {
    s.clean(a.dir_path, a.all.unwrap_or_default())
}
