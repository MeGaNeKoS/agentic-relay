use super::*;

#[test]
fn a_failed_hook_install_is_the_install_error() {
    let result = finish_install(Ok(()), || Ok(()), || Err(anyhow!("hooks file is not a JSON object")));

    assert_eq!(result.unwrap_err().to_string(), "hooks file is not a JSON object");
}

#[test]
fn a_failed_hook_removal_is_reported_after_the_skills_are_removed() {
    let skills_touched = Cell::new(false);

    let result = finish_uninstall(
        Ok(()),
        || {
            skills_touched.set(true);
            Ok(())
        },
        || Err(anyhow!("parsing hooks.json")),
    );

    assert_eq!(result.unwrap_err().to_string(), "parsing hooks.json");
    assert!(skills_touched.get());
}
