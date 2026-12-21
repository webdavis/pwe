mod support;

use support::Scratch;

#[test]
fn help_prints_how_to_use_every_command_and_exits_0() {
    let scratch = Scratch::new("help");

    let ran = scratch.pwe(&["help"]).output().unwrap();

    let printed = String::from_utf8_lossy(&ran.stdout);
    for usage in [
        "  pwe rex get loader",
        "  pwe agent list",
        "  pwe statusbar [--detail] [--width <columns>]",
        "  pwe clipboard get kind [--pasteboard <name>]",
        "  pwe service run",
        "  pwe rex session-start --agent omp",
        "  pwe agent history 01a2 --output json",
        "  pwe statusbar --detail --width 120",
        "  pwe clipboard get kind\n",
        "  launchctl bootstrap gui/$(id -u)",
    ] {
        assert!(printed.contains(usage), "{usage:?} not in {printed}");
    }
    assert_eq!(String::from_utf8_lossy(&ran.stderr), "");
    assert_eq!(ran.status.code(), Some(0));
}
