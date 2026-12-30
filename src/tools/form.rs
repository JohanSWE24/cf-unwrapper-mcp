use super::*;
pub(crate) fn list_forms(s: &State, a: ListFormsArgs) -> Result {
    read(s, &a.dir_path, |d| {
        let base = object(d, &a.object_path)?.join("Forms");
        let mut names = vec![];
        if base.is_dir() {
            for f in files(&base)? {
                if f.parent() == Some(&base) && f.extension().is_some_and(|x| x == "xml") {
                    names.push(rel(&base, &f.with_extension("")))
                }
            }
        }
        Ok(json!({"forms":names}))
    })
}
pub(crate) fn read_form(s: &State, a: ReadFormArgs) -> Result {
    read(s, &a.dir_path, |d| {
        let base = object(d, &a.object_path)?.join("Forms");
        let p = base.join(name(&a.form_name)?).join("Ext/Form.xml");
        if !files(&base)?.contains(&p) {
            return Err(bad("managed form not found"));
        }
        Ok(json!({"xml":text(&p)?}))
    })
}
