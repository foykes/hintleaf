//! Data leaving the adapter is restricted to fixed labels, counts and timings.
use hintleaf::discovery::ax_modifiers;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Target {
    pub client: &'static str,
    pub key: &'static str,
    mask: u32,
    character: char,
}

impl Target {
    pub fn identify(expected: &str, bundle: &str) -> Option<Self> {
        // IDs identify the app, not an open document or a mode of a combined app.
        let (client, key, mask, character) = match (expected, bundle) {
            ("telegram", "ru.keepcoder.Telegram") => ("telegram-mac", "Cmd+K", 0, 'K'),
            ("telegram", "com.tdesktop.Telegram") => ("telegram-desktop", "Cmd+F", 0, 'F'),
            ("telegram", "org.telegram.desktop") => ("telegram-lite", "Cmd+F", 0, 'F'),
            ("figma", "com.figma.Desktop") => ("figma", "Shift+1", 9, '1'),
            ("vscode", "com.microsoft.VSCode") => ("vscode", "Shift+Cmd+P", 1, 'P'),
            ("vscode", "com.microsoft.VSCodeInsiders") => {
                ("vscode-insiders", "Shift+Cmd+P", 1, 'P')
            }
            ("codex", "com.openai.codex") => ("codex-bundle", "Cmd+N", 0, 'N'),
            _ => return None,
        };
        Some(Self {
            client,
            key,
            mask,
            character,
        })
    }
}

#[derive(Default)]
pub struct Stats {
    pub nodes: usize,
    pub items: usize,
    pub partial: bool,
    recognized: usize,
    other: usize,
    matched: bool,
}
impl Stats {
    pub fn item(
        &mut self,
        target: Target,
        character: Option<char>,
        mask: Option<u32>,
        special: bool,
    ) {
        self.items += 1;
        if let (Some(key), Some(_)) = (
            character.filter(|key| !key.is_control() && !('\u{f700}'..='\u{f8ff}').contains(key)),
            ax_modifiers(mask),
        ) {
            self.recognized += 1;
            self.matched |=
                mask == Some(target.mask) && key.eq_ignore_ascii_case(&target.character);
        } else if character.is_some() || special {
            self.other += 1;
        }
    }
    pub fn exhausted(&self, depth: usize, elapsed: Duration) -> bool {
        depth > 12 || self.nodes >= 4000 || elapsed >= Duration::from_millis(1500)
    }
    pub fn render(&self, target: Target, elapsed: Duration, window_checked: bool) -> String {
        let status = if self.partial {
            "partial"
        } else if self.recognized == 0 {
            "no-character-bindings"
        } else {
            "sampled"
        };
        format!(
            "app={} status={} nodes={} items={} bindings={} other={} key={} seen={} window_checked={} ms={}",
            target.client,
            status,
            self.nodes,
            self.items,
            self.recognized,
            self.other,
            target.key,
            self.matched,
            window_checked,
            elapsed.as_millis()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_other_apps_and_unrelated_bundles() {
        for (requested, actual) in [
            ("codex", "com.microsoft.VSCode"),
            ("codex", "com.openai.chat"),
            ("figma", "com.apple.Safari"),
            ("telegram", "ru.keepcoder.Telegram.helper"),
            ("vscode", ""),
        ] {
            assert!(Target::identify(requested, actual).is_none());
        }
    }
    #[test]
    fn telegram_clients_are_distinct() {
        let ids = [
            "ru.keepcoder.Telegram",
            "com.tdesktop.Telegram",
            "org.telegram.desktop",
        ];
        let clients = ids.map(|id| Target::identify("telegram", id).unwrap().client);
        assert_eq!(
            clients,
            ["telegram-mac", "telegram-desktop", "telegram-lite"]
        );
    }
    #[test]
    fn four_controls_from_synthetic_metadata() {
        for (choice, id, key, mask) in [
            ("telegram", "ru.keepcoder.Telegram", 'k', 0),
            ("figma", "com.figma.Desktop", '1', 9),
            ("vscode", "com.microsoft.VSCode", 'P', 1),
            ("codex", "com.openai.codex", 'N', 0),
        ] {
            let target = Target::identify(choice, id).unwrap();
            let mut s = Stats::default();
            s.item(target, Some(key), None, false);
            s.item(target, None, Some(0), true);
            s.item(target, Some('\u{f700}'), Some(0), true);
            s.item(target, Some(key), Some(mask ^ 8), false);
            assert!(!s.matched);
            s.item(target, Some(key), Some(mask), false);
            assert!(s.matched);
            assert_eq!(s.recognized, 2);
            assert_eq!(s.other, 3);
            assert!(
                s.render(target, Duration::ZERO, true)
                    .contains("status=sampled")
            );
        }
    }
    #[test]
    fn bounds_and_incomplete_results() {
        let mut s = Stats::default();
        assert!(!s.exhausted(12, Duration::from_millis(1499)));
        assert!(s.exhausted(13, Duration::ZERO));
        assert!(s.exhausted(0, Duration::from_millis(1500)));
        s.nodes = 4000;
        assert!(s.exhausted(0, Duration::ZERO));
        s.partial = true;
        let target = Target::identify("codex", "com.openai.codex").unwrap();
        assert!(
            s.render(target, Duration::ZERO, false)
                .contains("status=partial")
        );
    }
}
