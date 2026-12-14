use std::process::Command;

#[test]
fn version_reports_foundation_version() -> Result<(), Box<dyn std::error::Error>> {
    let result = Command::new(env!("CARGO_BIN_EXE_cloudnas"))
        .arg("--version")
        .output()?;
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout)?.trim(),
        "CloudNAS 0.0.1 (protocol 1)"
    );
    Ok(())
}

#[test]
fn unsupported_command_fails() -> Result<(), Box<dyn std::error::Error>> {
    let result = Command::new(env!("CARGO_BIN_EXE_cloudnas"))
        .arg("install")
        .output()?;
    assert_eq!(result.status.code(), Some(2));
    Ok(())
}

#[test]
fn help_describes_current_scope() -> Result<(), Box<dyn std::error::Error>> {
    let result = Command::new(env!("CARGO_BIN_EXE_cloudnas"))
        .arg("--help")
        .output()?;
    assert!(result.status.success());
    assert!(String::from_utf8(result.stdout)?.contains("Development foundation only"));
    Ok(())
}
