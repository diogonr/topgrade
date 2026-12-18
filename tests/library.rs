use std::ffi::OsStr;

use clap::Parser;
use topgrade::{Args, ExecutionContext, Integration, Options, Outcome, Runner, Settings};

#[test]
fn dispatch_without_running_an_updater() -> color_eyre::Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("topgrade.toml");
    std::fs::write(&file, "[misc]\n")?;
    let flags = [
        "topgrade",
        "--dry-run",
        "--no-ask-retry",
        "--show-skipped",
        "--only",
        "krew",
        "--config",
    ];
    let args = Args::try_parse_from(flags.iter().map(OsStr::new).chain([file.as_os_str()]))?;
    let settings = Settings::load(args)?;
    assert!(settings.run_type().dry());
    #[cfg(target_os = "linux")]
    let distribution = topgrade::steps::linux::Distribution::detect();
    let ctx = ExecutionContext::new(
        settings.run_type(),
        None,
        &settings,
        #[cfg(target_os = "linux")]
        &distribution,
    );
    let mut runner = Runner::new(&ctx);
    let _step = topgrade::steps::generic::run_krew_upgrade;
    Integration::Krew.run(&mut runner, &ctx)?;
    // Krew may be installed (dry command) or missing (explicit skip).
    assert!(matches!(
        runner.report().as_slice(),
        [(_, Outcome::Success | Outcome::Skipped(_))]
    ));

    // Dispatch succeeds even when the step fails. Consumers must read the report.
    runner.execute(Integration::Krew, "synthetic", || {
        Err(std::io::Error::other("test failure").into())
    })?;
    assert!(runner.report()[1].1.failed());
    Ok(())
}

#[test]
fn run_reports_each_custom_command() -> color_eyre::Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("topgrade.toml");
    // The options win over the file: no retry prompt and no notification.
    std::fs::write(
        &file,
        "[misc]\nonly = [\"custom_commands\"]\nask_retry = true\nnotify_end = \"always\"\n\n[commands]\nfine = \"true\"\nbroken = \"exit 42\"\n",
    )?;
    let settings = Settings::for_library(Options {
        config: Some(file),
        ..Options::default()
    })?;
    assert!(!settings.ask_retry());
    let report = topgrade::run(&settings)?;
    assert_eq!(
        report.steps,
        [
            ("fine".to_owned(), Outcome::Success),
            ("broken".to_owned(), Outcome::Failure)
        ]
    );
    assert!(report.failed && !report.interrupted);
    Ok(())
}
