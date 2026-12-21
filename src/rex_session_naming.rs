const NAMES_SESSIONS: &str = "<key>rex.agents.names-sessions</key>";

const FORMS: [(&str, bool); 6] = [
    ("<true/>", true),
    ("<integer>1</integer>", true),
    ("<string>1</string>", true),
    ("<false/>", false),
    ("<integer>0</integer>", false),
    ("<string>0</string>", false),
];

pub fn session_naming(settings: &str) -> Option<bool> {
    let (_, held) = settings.split_once(NAMES_SESSIONS)?;
    let held = held.trim_start();
    FORMS
        .into_iter()
        .find(|(form, _)| held.starts_with(form))
        .map(|(_, naming)| naming)
}
