use super::*;

#[test]
fn a_failed_service_registration_writes_no_skills_or_hook() {
    let skills_touched = Cell::new(false);
    let hook_touched = Cell::new(false);

    let result = finish_install(Err(anyhow!("registering failed")), || {
        skills_touched.set(true);
        Ok(())
    }, || {
        hook_touched.set(true);
        Ok(())
    });

    assert!(result.is_err());
    assert!(!skills_touched.get());
    assert!(!hook_touched.get());
}
