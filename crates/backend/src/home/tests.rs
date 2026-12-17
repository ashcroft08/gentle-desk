use super::*;

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn env() -> HomeEnv {
    HomeEnv {
        user_home: Some(PathBuf::from("/u")),
        ..HomeEnv::default()
    }
}

#[test]
fn with_no_home_flag_the_home_is_isolated() {
    assert_eq!(
        with_home_flag(os(&["--model", "m"]), &env()),
        os(&["--model", "m", "--isolated"])
    );
}

#[test]
fn an_explicit_home_flag_is_kept_untouched() {
    for args in [
        &["--isolated"][..],
        &["--home", "/x"],
        &["--model", "m", "--isolated"],
    ] {
        assert_eq!(with_home_flag(os(args), &env()), os(args));
    }
}

#[test]
fn gentle_shell_home_becomes_a_home_flag_when_no_flag_is_given() {
    let env = HomeEnv {
        gentle_shell_home: Some(PathBuf::from("/custom")),
        ..env()
    };
    assert_eq!(with_home_flag(os(&[]), &env), os(&["--home", "/custom"]));
    // An explicit flag still wins.
    assert_eq!(
        with_home_flag(os(&["--isolated"]), &env),
        os(&["--isolated"])
    );
}

#[test]
fn isolated_lives_under_gentle_shell_agent() {
    assert_eq!(
        agent_dir(&os(&["--isolated"]), &env()),
        Some(PathBuf::from("/u/.gentle-shell/agent"))
    );
}

#[test]
fn no_flag_means_isolated() {
    assert_eq!(
        agent_dir(&os(&["--model", "m"]), &env()),
        Some(PathBuf::from("/u/.gentle-shell/agent"))
    );
}

#[test]
fn a_legacy_link_flag_no_longer_selects_the_pi_home() {
    assert_eq!(
        with_home_flag(os(&["--model", "m", "--link"]), &env()),
        os(&["--model", "m", "--link", "--isolated"]),
        "the app always passes an isolated home; --link is no longer a home flag"
    );
    assert_eq!(
        agent_dir(&os(&["--link"]), &env()),
        Some(PathBuf::from("/u/.gentle-shell/agent")),
        "a legacy --link argument cannot move the desk onto ~/.pi/agent"
    );
}

#[test]
fn an_explicit_home_wins_over_everything() {
    let env = HomeEnv {
        gentle_shell_home: Some(PathBuf::from("/other")),
        ..env()
    };
    assert_eq!(
        agent_dir(&os(&["--home", "/x", "--isolated"]), &env),
        Some(PathBuf::from("/x"))
    );
}

#[test]
fn gentle_shell_home_applies_when_no_flag_is_given() {
    let env = HomeEnv {
        gentle_shell_home: Some(PathBuf::from("/custom")),
        ..env()
    };
    assert_eq!(agent_dir(&os(&[]), &env), Some(PathBuf::from("/custom")));
}

#[test]
fn without_a_user_home_isolated_cannot_be_resolved() {
    assert_eq!(agent_dir(&os(&["--isolated"]), &HomeEnv::default()), None);
}

#[test]
fn a_dangling_home_flag_resolves_to_nothing_useful() {
    assert_eq!(agent_dir(&os(&["--home"]), &env()), None);
}
