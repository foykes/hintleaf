//! No text fields, window titles, menu labels, window lists or event monitors.
//! All AppKit and CF objects live on the calling thread for a single short sample.
use crate::model::{Stats, Target};
use objc2_app_kit::NSWorkspace;
use objc2_application_services::{
    AXCopyMultipleAttributeOptions, AXError, AXIsProcessTrusted, AXUIElement,
};
use objc2_core_foundation::{CFArray, CFNumber, CFRetained, CFString, CFType};
use std::ptr::{self, NonNull};
use std::time::Instant;

type Ax = CFRetained<AXUIElement>;

pub fn trusted() -> bool {
    // SAFETY: this parameterless query never prompts or changes permissions.
    unsafe { AXIsProcessTrusted() }
}

fn one(el: &AXUIElement, name: &str) -> Result<CFRetained<CFType>, AXError> {
    let mut raw = ptr::null();
    // SAFETY: valid mutable out slot. On success Copy transfers a +1 CF value.
    let rc = unsafe { el.copy_attribute_value(&CFString::from_str(name), NonNull::from(&mut raw)) };
    if rc != AXError::Success {
        return Err(rc);
    }
    let ptr = NonNull::new(raw.cast_mut()).ok_or(AXError::NoValue)?;
    // SAFETY: the unique Copy result is consumed once and released by CFRetained.
    Ok(unsafe { CFRetained::from_raw(ptr) })
}
fn element(el: &AXUIElement, name: &str) -> Result<Ax, AXError> {
    one(el, name)?
        .downcast::<AXUIElement>()
        .map_err(|_| AXError::IllegalArgument)
}
fn batch(el: &AXUIElement, keys: &CFArray<CFString>) -> Result<CFRetained<CFArray>, AXError> {
    let mut raw = ptr::null();
    // SAFETY: keys contains only CFStrings. The output slot lives through the call.
    let rc = unsafe {
        el.copy_multiple_attribute_values(
            keys.as_ref(),
            AXCopyMultipleAttributeOptions::empty(),
            NonNull::from(&mut raw),
        )
    };
    if rc != AXError::Success {
        return Err(rc);
    }
    let ptr = NonNull::new(raw.cast_mut()).ok_or(AXError::NoValue)?;
    // SAFETY: AXUIElementCopyMultipleAttributeValues returns an owned CFArray.
    Ok(unsafe { CFRetained::from_raw(ptr) })
}
// Restricted to CF arrays returned by AX or constructed from CF objects in tests.
fn at(a: &CFArray, i: usize) -> Option<&CFType> {
    if i >= a.len() {
        return None;
    }
    // SAFETY: the immutable AX array owns CF objects, including AXValue errors
    // and CFNull placeholders. The borrow cannot outlive the array.
    unsafe { a.value_at_index(i as isize).cast::<CFType>().as_ref() }
}
fn number(a: &CFArray, i: usize) -> Option<u32> {
    at(a, i)?
        .downcast_ref::<CFNumber>()?
        .as_i32()?
        .try_into()
        .ok()
}
fn string(a: &CFArray, i: usize) -> Option<String> {
    at(a, i)?
        .downcast_ref::<CFString>()
        .map(ToString::to_string)
}
fn binding(a: &CFArray, target: Target, stats: &mut Stats) {
    let key = string(a, 2).and_then(|v| {
        let mut chars = v.chars();
        let c = chars.next()?;
        chars.next().is_none().then_some(c)
    });
    let special = number(a, 4).is_some_and(|v| v > 0) || number(a, 5).is_some();
    stats.item(target, key, number(a, 3), special);
}

// Even a successful batch may contain CFNull or AXValue errors per field.
fn inspect<'a>(values: &'a CFArray, target: Target, stats: &mut Stats) -> Option<&'a CFArray> {
    if values.len() != 6 {
        stats.partial = true;
    }
    let children = at(values, 1).and_then(|v| v.downcast_ref::<CFArray>());
    match string(values, 0).as_deref() {
        Some("AXMenuItem") => binding(values, target, stats),
        Some("AXMenuBar" | "AXMenuBarItem" | "AXMenu") => {
            if children.is_none() {
                stats.partial = true;
            }
        }
        None => {
            stats.partial = true;
            return None;
        }
        _ => return None,
    }
    children
}

fn window(app: &AXUIElement) -> Result<Option<Ax>, &'static str> {
    match element(app, "AXFocusedWindow") {
        Ok(win) => Ok(Some(win)),
        Err(AXError::NoValue | AXError::AttributeUnsupported) => Ok(None),
        Err(_) => Err("window-unavailable"),
    }
}

struct Reader {
    target: Target,
    keys: CFRetained<CFArray<CFString>>,
    start: Instant,
    stats: Stats,
}
impl Reader {
    fn walk(&mut self, el: &AXUIElement, depth: usize) {
        if self.stats.exhausted(depth, self.start.elapsed()) {
            self.stats.partial = true;
            return;
        }
        self.stats.nodes += 1;
        let Ok(values) = batch(el, &self.keys) else {
            self.stats.partial = true;
            return;
        };
        let Some(children) = inspect(&values, self.target, &mut self.stats) else {
            return;
        };
        for i in 0..children.len() {
            if self.stats.exhausted(depth + 1, self.start.elapsed()) {
                self.stats.partial = true;
                break;
            }
            if let Some(child) = at(children, i).and_then(|obj| obj.downcast_ref::<AXUIElement>()) {
                self.walk(child, depth + 1);
            } else {
                self.stats.partial = true;
            }
        }
    }
}

fn foreground(expected: &str) -> Result<(Target, i32), &'static str> {
    let ws = NSWorkspace::sharedWorkspace();
    let app = ws.frontmostApplication().ok_or("no-foreground")?;
    let bundle = app.bundleIdentifier().ok_or("unknown-target")?;
    let target = Target::identify(expected, &bundle.to_string()).ok_or("wrong-target")?;
    let pid = app.processIdentifier();
    if pid <= 0
        || ws
            .menuBarOwningApplication()
            .is_none_or(|owner| owner.processIdentifier() != pid)
    {
        return Err("menu-owner-mismatch");
    }
    Ok((target, pid))
}
fn focused(system: &AXUIElement, pid: i32) -> Result<Ax, &'static str> {
    let front = element(system, "AXFocusedApplication").map_err(|_| "no-ax-foreground")?;
    let mut current = 0;
    // SAFETY: valid stack out slot. No UI action is performed.
    if unsafe { front.pid(NonNull::from(&mut current)) } != AXError::Success || current != pid {
        return Err("focus-changed");
    }
    Ok(front)
}

pub fn sample(expected: &str) -> Result<String, &'static str> {
    if !trusted() {
        return Err("access-denied");
    }
    let (target, pid) = foreground(expected)?;
    // SAFETY: the system-wide element has no preconditions. This timeout
    // affects only this one-shot diagnostic process, not the sampled app.
    let system = unsafe { AXUIElement::new_system_wide() };
    if unsafe { system.set_messaging_timeout(0.15) } != AXError::Success {
        return Err("timeout-unavailable");
    }
    let app = focused(&system, pid)?;
    let before = window(&app)?;
    let names = [
        "AXRole",
        "AXChildren",
        "AXMenuItemCmdChar",
        "AXMenuItemCmdModifiers",
        "AXMenuItemCmdGlyph",
        "AXMenuItemCmdVirtualKey",
    ];
    let keys = CFArray::from_retained_objects(&names.map(CFString::from_str));
    let start = Instant::now();
    let menu = element(&app, "AXMenuBar").map_err(|e| match e {
        AXError::APIDisabled => "access-denied",
        AXError::CannotComplete => "unresponsive",
        AXError::AttributeUnsupported | AXError::NoValue => "no-menu",
        _ => "ax-error",
    })?;
    let mut reader = Reader {
        target,
        keys,
        start,
        stats: Stats::default(),
    };
    reader.walk(&menu, 0);
    let elapsed = start.elapsed();
    if elapsed.as_millis() >= 1500 {
        reader.stats.partial = true
    }
    if !trusted() {
        return Err("access-denied");
    }
    let same = focused(&system, pid)?;
    let after = window(&same)?;
    if before != after || foreground(expected)? != (target, pid) {
        return Err("focus-changed");
    }
    Ok(reader.stats.render(target, elapsed, before.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_children_on_a_menu_is_incomplete() {
        let menu = CFString::from_str("AXMenu");
        let bad = CFNumber::new_i32(2);
        let sample = CFArray::<CFType>::from_objects(&[&menu, &bad, &bad, &bad, &bad, &bad]);
        let target = Target::identify("figma", "com.figma.Desktop").unwrap();
        let mut stats = Stats::default();
        assert!(inspect((*sample).as_ref(), target, &mut stats).is_none());
        assert!(stats.partial);
    }
    #[test]
    fn batch_decodes_cf_types_without_accessibility_permission() {
        let role = CFString::from_str("AXMenuItem");
        let character = CFString::from_str("p");
        let mask = CFNumber::new_i32(1);
        let sample = CFArray::<CFType>::from_objects(&[&role, &role, &character, &mask]);
        let values: &CFArray = (*sample).as_ref();
        assert_eq!(string(values, 0).as_deref(), Some("AXMenuItem"));
        assert_eq!(number(values, 2), None);
        assert_eq!(number(values, 3), Some(1));
        assert!(at(values, 4).is_none());
        let target = Target::identify("vscode", "com.microsoft.VSCode").unwrap();
        let mut stats = Stats::default();
        assert!(inspect(values, target, &mut stats).is_none());
        assert!(stats.partial);
        assert!(
            stats
                .render(target, Default::default(), true)
                .contains("seen=true")
        );
    }
}
