use gentle_core::i18n::Language;
use gentle_desk_lib::update_run::package_command;

#[test]
fn pi_install_lines_are_rewritten_to_gentle_shell() {
    let (display, args) = package_command("pi install npm:pi-usage-sources", Language::En).unwrap();
    assert_eq!(display, "gentle-shell install npm:pi-usage-sources");
    assert_eq!(args, vec!["install", "npm:pi-usage-sources"]);

    let (display, args) = package_command("  gentle-shell remove npm:foo ", Language::Es).unwrap();
    assert_eq!(display, "gentle-shell remove npm:foo");
    assert_eq!(args, vec!["remove", "npm:foo"]);
}

#[test]
fn other_commands_and_shell_metacharacters_are_refused() {
    for line in [
        "",
        "pi",
        "npm install foo",
        "pi search foo",
        "pi install foo; rm -rf /",
        "pi install foo && whoami",
        "pi install $(whoami)",
        "pi install foo | cat",
    ] {
        assert!(
            package_command(line, Language::En).is_err(),
            "{line:?} must be refused"
        );
    }
}
