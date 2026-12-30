use super::*;
pub(crate) fn get_metadata(s: &State, a: GetMetadataArgs) -> Result {
    read(s, &a.dir_path, |d| {
        Ok(json!({"xml":text(&object(d,&a.object_path)?.with_extension("xml"))?}))
    })
}
