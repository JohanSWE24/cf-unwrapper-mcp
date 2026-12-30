//! Generate a minimal synthetic external processor without customer data.
fn main() -> anyhow::Result<()> {
    let data = cf_unwrapper::xml::imp::new_external("Demo").map_err(anyhow::Error::msg)?;
    std::fs::write("tests/fixtures/Demo.epf", data)?;
    Ok(())
}
