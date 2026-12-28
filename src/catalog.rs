//! Built-in demonstration profiles. A missing platform never borrows another one's keys.
pub const TABLE: &str = include_str!("../profiles/demo.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub group: &'static str,
    pub title: &'static str,
    pub shortcut: &'static str,
}

pub fn find<'a>(app: &'a str, os: &str, query: &str) -> impl Iterator<Item = Row> + 'a {
    let column = match os {
        "mac" => 3,
        "windows" => 4,
        "linux" => 5,
        _ => 6,
    };
    let terms = query.to_lowercase().replace(['+', ' '], "");
    TABLE.lines().skip(1).filter_map(move |line| {
        let parts: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().ok()?;
        let key = *parts.get(column)?;
        if parts[0] != app || key == "-" {
            return None;
        }
        let row = Row {
            group: parts[1],
            title: parts[2],
            shortcut: key,
        };
        [row.group, row.title, row.shortcut]
            .iter()
            .any(|v| v.to_lowercase().replace(['+', ' '], "").contains(&terms))
            .then_some(row)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_well_formed() {
        let mut commands = std::collections::BTreeSet::new();
        for line in TABLE.lines().skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            assert_eq!(row.len(), 6);
            assert!(row.iter().all(|v| !v.trim().is_empty()));
            assert!(commands.insert((row[0], row[1], row[2])));
            assert!(row[3..].iter().any(|key| *key != "-"));
        }
    }
    #[test]
    fn no_cross_platform_or_cross_app_guesses() {
        assert_eq!(find("photoshop", "linux", "").count(), 0);
        assert_eq!(find("unknown", "mac", "").count(), 0);
        assert_eq!(find("firefox", "bsd", "").count(), 0);
        assert_eq!(find("finder", "mac", "Кисть").count(), 0);
    }
    #[test]
    fn mac_test_profiles_use_their_own_shortcuts() {
        for (app, query, expected) in [
            ("telegram", "Быстрый поиск", "Cmd+K"),
            ("figma", "Показать весь макет", "Shift+1"),
            ("vscode", "Палитра команд", "Shift+Cmd+P"),
            ("codex", "Нижняя панель", "Cmd+J"),
        ] {
            assert_eq!(find(app, "mac", query).next().unwrap().shortcut, expected);
            if app != "vscode" {
                assert!(find(app, "linux", "").next().is_none());
                assert!(find(app, "windows", "").next().is_none());
            }
        }
        assert_eq!(
            find("codex", "mac", "Cmd+J").next().unwrap().title,
            "Нижняя панель"
        );
        assert_eq!(
            find("photoshop", "mac", "Cmd+J").next().unwrap().title,
            "Слой через копирование"
        );
    }
    #[test]
    fn find_by_name_or_combination() {
        assert_eq!(
            find("photoshop", "mac", "СЛОЙ ЧЕРЕЗ")
                .next()
                .unwrap()
                .shortcut,
            "Cmd+J"
        );
        assert_eq!(
            find("photoshop", "windows", "ctrl j").next().unwrap().title,
            "Слой через копирование"
        );
        assert_eq!(
            find("vscode", "linux", "zen").next().unwrap().shortcut,
            "Ctrl+K Z"
        );
    }
}
