//! Conversions at the desktop boundary. Inputs here are metadata, never input events.
//! This module makes no platform calls and does not infer a key from a displayed label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub command: bool,
    pub shift: bool,
    pub option: bool,
    pub control: bool,
}

/// AX uses a *negative* bit for Command. A missing mask has unknown semantics.
pub fn ax_modifiers(raw: Option<u32>) -> Option<Modifiers> {
    let mask = raw.filter(|v| v & !15 == 0)?;
    Some(Modifiers {
        command: mask & 8 == 0,
        shift: mask & 1 != 0,
        option: mask & 2 != 0,
        control: mask & 4 != 0,
    })
}

fn nonempty(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty()).then_some(s)
}

/// UIA AccessKey is intentionally not an argument. An HMENU hint is only text.
#[derive(Debug, PartialEq, Eq)]
pub enum WindowsBinding<'a> {
    Accelerator(&'a str),
    MenuHint(&'a str),
}

pub fn windows_binding<'a>(
    accelerator_key: Option<&'a str>,
    menu_item: Option<&'a str>,
) -> Option<WindowsBinding<'a>> {
    if let Some(keys) = accelerator_key.and_then(nonempty) {
        return Some(WindowsBinding::Accelerator(keys));
    }
    let (_, hint) = menu_item?.split_once('\t')?;
    nonempty(hint).map(WindowsBinding::MenuHint)
}

/// AT-SPI encodes mnemonic, menu traversal and accelerator in distinct fields.
pub fn atspi_accelerator(binding: &str) -> Option<&str> {
    let mut fields = binding.split(';');
    let accelerator = fields.nth(2)?;
    if fields.next().is_some() {
        return None;
    }
    nonempty(accelerator)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_is_implicit_only_for_a_known_mask() {
        assert_eq!(ax_modifiers(None), None);
        assert_eq!(ax_modifiers(Some(16)), None);
        assert_eq!(
            ax_modifiers(Some(0)),
            Some(Modifiers {
                command: true,
                ..Default::default()
            })
        );
        assert_eq!(ax_modifiers(Some(8)), Some(Modifiers::default()));
        assert_eq!(
            ax_modifiers(Some(12)),
            Some(Modifiers {
                control: true,
                ..Default::default()
            })
        );
        assert_eq!(
            ax_modifiers(Some(7)),
            Some(Modifiers {
                command: true,
                shift: true,
                option: true,
                control: true
            })
        );
    }
    #[test]
    fn windows_prefers_reported_binding_to_text() {
        use WindowsBinding::*;
        assert_eq!(
            windows_binding(Some(" Ctrl+K "), Some("Open\tCtrl+O")),
            Some(Accelerator("Ctrl+K"))
        );
        assert_eq!(
            windows_binding(Some(" "), Some("&Close\tAlt+F4")),
            Some(MenuHint("Alt+F4"))
        );
        assert_eq!(windows_binding(None, Some("&File")), None);
        assert_eq!(windows_binding(None, Some("Fichier\t ")), None);
    }
    #[test]
    fn linux_preserves_empty_fields() {
        assert_eq!(atspi_accelerator(";;<Control>o"), Some("<Control>o"));
        assert_eq!(atspi_accelerator("O;<Alt>f:o;"), None);
        assert_eq!(atspi_accelerator("O;<Alt>f:o"), None);
        assert_eq!(atspi_accelerator(""), None);
        assert_eq!(atspi_accelerator(";;A;B"), None);
    }
}
