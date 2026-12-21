#[cfg(test)]
mod tests;

use environment::{FailureKind, SourceFailure};

const NAMES_SESSIONS: &str = "<key>rex.agents.names-sessions</key>";

const FORMS: [(&str, bool); 6] = [
    ("<true/>", true),
    ("<integer>1</integer>", true),
    ("<string>1</string>", true),
    ("<false/>", false),
    ("<integer>0</integer>", false),
    ("<string>0</string>", false),
];

pub fn session_naming(settings: &str) -> Result<Option<bool>, SourceFailure> {
    if !settings.trim_end().ends_with("</plist>") {
        return Err(SourceFailure {
            kind: FailureKind::Unreadable,
            message: "defaults did not answer with the Rex app's settings".to_string(),
        });
    }
    let Some((_, held)) = settings.split_once(NAMES_SESSIONS) else {
        return Ok(None);
    };
    let held = held.trim_start();
    Ok(FORMS
        .into_iter()
        .find(|(form, _)| held.starts_with(form))
        .map(|(_, naming)| naming))
}
