// SPDX-License-Identifier: MIT
//! The standard Edit menu — what makes `Cmd+C/V/X/A/Z` reach a focused control.
//!
//! winit installs a menu bar with an application menu only (About, Services,
//! Hide, Quit). A macOS app with no Edit menu has no `paste:` item, and Cocoa
//! turns `Cmd+V` into a *menu action* rather than a key event, so the keystroke
//! goes nowhere: Floom's native text field could not be pasted into, and every
//! Floom app looked like it had no clipboard. The same applies to `Cmd+C`,
//! `Cmd+X`, `Cmd+A` and undo.
//!
//! Every item targets `nil`, i.e. the responder chain, so whoever is first
//! responder handles it — the field editor inside our `NSTextField`/`NSTextView`
//! today, a table view or a custom responder tomorrow. Nothing here is
//! Floom-specific: it is the menu AppKit applications are expected to have.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::{NSString, ns_string};

/// Add the Edit menu to the application's menu bar, once.
///
/// Idempotent: a menu bar that already carries an "Edit" submenu (a host app's
/// own, or a second call) is left alone. Must run on the main thread.
pub fn install_edit_menu() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let Some(menubar) = app.mainMenu() else {
        // winit creates it before the first window; if it is missing there is
        // nothing to append to and no place to guess at.
        return;
    };
    if already_installed(&menubar) {
        return;
    }

    let edit = NSMenu::initWithTitle(NSMenu::alloc(mtm), ns_string!("Edit"));
    edit.addItem(&item(mtm, "Undo", "undo:", "z", false));
    edit.addItem(&item(mtm, "Redo", "redo:", "Z", false));
    edit.addItem(&NSMenuItem::separatorItem(mtm));
    edit.addItem(&item(mtm, "Cut", "cut:", "x", false));
    edit.addItem(&item(mtm, "Copy", "copy:", "c", false));
    edit.addItem(&item(mtm, "Paste", "paste:", "v", false));
    edit.addItem(&item(mtm, "Select All", "selectAll:", "a", false));

    let holder = NSMenuItem::new(mtm);
    holder.setSubmenu(Some(&edit));
    menubar.addItem(&holder);
}

fn already_installed(menubar: &NSMenu) -> bool {
    (0..menubar.numberOfItems()).any(|index| {
        menubar
            .itemAtIndex(index)
            .and_then(|entry| entry.submenu())
            .is_some_and(|submenu| submenu.title().to_string() == "Edit")
    })
}

/// One item with a selector target of `nil`, so the responder chain decides.
///
/// An uppercase `key` is the shift-modified form of its lowercase sibling, which
/// is the AppKit convention (`Cmd+Shift+Z` for redo).
fn item(
    mtm: MainThreadMarker,
    title: &str,
    selector: &str,
    key: &str,
    shift: bool,
) -> Retained<NSMenuItem> {
    let title = NSString::from_str(title);
    let key: Retained<NSString> = NSString::from_str(key);
    let action = match selector {
        "undo:" => sel!(undo:),
        "redo:" => sel!(redo:),
        "cut:" => sel!(cut:),
        "copy:" => sel!(copy:),
        "paste:" => sel!(paste:),
        "selectAll:" => sel!(selectAll:),
        // Unreachable: every caller passes one of the names above.
        _ => sel!(noop:),
    };
    // SAFETY: `action` is one of the six responder-chain selectors above and the
    // target is `nil`, so AppKit only sends it to a responder that implements
    // it; `allowsUndo`-style preconditions live in the responder, not here.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &title,
            Some(action),
            &key,
        )
    };
    if shift || key.to_string().chars().any(|c| c.is_ascii_uppercase()) {
        item.setKeyEquivalentModifierMask(
            NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
        );
    }
    item
}
