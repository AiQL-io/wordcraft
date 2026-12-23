//! A page that keeps the files ([`crate::Services::host_files`], the web build's `?files=host`): this window edits the
//! one document the page sends. What makes, opens, closes, renames or copies a file, and the pages about the app, are
//! the page's to offer, so the user's way to them is refused here and not shown.
//!
//! Only [`WordApp::run`] (the user) is refused: the page itself runs any command through `window.wordcraft`.

use std::sync::Arc;

use super::{Value, WordApp, json};

/// Refused whatever their parameters.
const PAGE_KEEPS: &[&str] = &[
    "file.new",
    "file.newFromTemplate",
    "file.open",
    "file.recover",
    "file.close",
    "file.closeDocument",
    "file.saveAs",
    "file.saveTemplate",
    "file.rename",
    "file.autosave",
    "file.encrypt",
    "file.exportPdf",
    "file.exportPng",
    "file.printPdf",
    "file.strictReport",
    "file.versions",
    "file.listTemplates",
    "view.newWindow",
    // These two open their result as a new document beside this one.
    "mailings.finish",
    "mailings.labels",
    "ui.openFileDialog",
    "ui.saveAsTemplate",
    "ui.fileBrowser",
    "ui.checkForUpdates",
    "ui.discord",
    "ui.quit",
];

/// The dialogs `ui.dialog` opens by name that belong to the page or are about the app.
const PAGE_DIALOGS: &[&str] =
    &["about", "contributors", "models", "languageData", "renameDocument", "encryptPassword", "discardRecovery", "reclaimBackups", "labels"];

/// The File pages still reached from this window: the Print button and the user's own settings.
const PAGES_KEPT: &[&str] = &["print", "options"];

impl WordApp {
    /// Whether the page keeps the files.
    pub(crate) fn host_files(&self) -> bool {
        self.services.host_files
    }

    /// Whether the File page `id` can be reached.
    pub(crate) fn file_page_shown(&self, id: &str) -> bool {
        !self.host_files() || PAGES_KEPT.contains(&id)
    }

    /// Whether the ribbon tab `name` is shown: File is the page's, and Help is only about the app.
    pub(crate) fn tab_shown(&self, name: &str) -> bool {
        !self.host_files() || !matches!(name, "File" | "Help")
    }

    /// Whether command `id` is the page's to do whatever its parameters, so no control offers it.
    pub(crate) fn host_keeps(&self, id: &str) -> bool {
        self.host_files() && PAGE_KEEPS.contains(&id)
    }

    /// The refusal for a command the user ran that is the page's to do; `None` lets it run.
    pub(super) fn host_refusal(&mut self, id: &str, params: &Value) -> Option<String> {
        if !self.host_files() || self.host_opening {
            return None;
        }
        let text = |key: &str| params.get(key).and_then(Value::as_str);
        let refused = self.host_keeps(id)
            || match id {
                "ui.backstage" => {
                    let opens = params.get("value").and_then(Value::as_bool).unwrap_or(!self.ui.backstage);
                    opens && !text("page").is_some_and(|page| PAGES_KEPT.contains(&page))
                }
                "ui.tab" => text("tab").is_some_and(|tab| !self.tab_shown(tab)),
                "ui.dialog" => text("name").is_some_and(|name| PAGE_DIALOGS.contains(&name)),
                // Without `add` the envelope is a new document; without anything yet, its dialog asks.
                "mailings.envelopes" => params.as_object().is_some_and(|p| !p.is_empty()) && params.get("add").and_then(Value::as_bool) != Some(true),
                _ => false,
            };
        refused.then(|| {
            let message = tl!("Files are managed on the page this editor is in").to_string();
            self.status(message.clone());
            message
        })
    }

    /// Opens a file that came as bytes from outside the window (the page that keeps the files, or the system).
    pub(super) fn open_bytes(&mut self, name: &str, bytes: &Arc<[u8]>) {
        let data = wordcraft_engine::cmd::insert::base64_encode(bytes.as_ref());
        let before = std::mem::replace(&mut self.host_opening, true);
        let opened = self.run("file.open", json!({"path": name, "data": data}));
        self.host_opening = before;
        if let Err(e) = opened {
            self.report_open_failure(name, &e);
        }
        self.ui.backstage = false;
    }
}

#[cfg(test)]
mod tests {
    use craft::platform::open::{DroppedFile, FileIntake, IntakeSender};

    use super::*;

    fn window(host_files: bool) -> (WordApp, IntakeSender) {
        let (intake, sender) = FileIntake::new(craft::host::Wake::none());
        let services = crate::Services { intake: Some(intake), host_files, ..Default::default() };
        (WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), services), sender)
    }

    fn drop(app: &mut WordApp, sender: &IntakeSender, name: &str, bytes: Vec<u8>) {
        sender.dropped(vec![DroppedFile { path: None, name: name.into(), bytes: Some(bytes.into()), handle: None }]);
        app.drain_inbox();
    }

    #[test]
    fn a_page_that_keeps_the_files_sends_the_document_and_the_user_cannot_replace_it() {
        let (mut app, sender) = window(true);
        sender.open_bytes("Plan.txt".into(), Arc::from(&b"From the page"[..]));
        app.drain_inbox();
        let sent = app.session.document_id();
        assert!(app.title_stem().contains("Plan"), "the page's document opens: {}", app.title_stem());
        app.run("text.insert", json!({"text": "Mine. "})).unwrap();

        for (id, params) in [
            ("file.new", json!({})),
            ("file.open", json!({"path": "x.txt", "data": "eA=="})),
            ("file.close", json!({})),
            ("file.rename", json!({"name": "Other"})),
            ("file.saveAs", json!({"path": "Other.docx"})),
            ("mailings.envelopes", json!({"delivery": "Ann"})),
            ("ui.backstage", json!({})),
            ("ui.backstage", json!({"value": true, "page": "export"})),
            ("ui.tab", json!({"tab": "File"})),
            ("ui.dialog", json!({"name": "about"})),
        ] {
            assert!(app.run(id, params).is_err(), "{id} is the page's");
        }
        drop(&mut app, &sender, "Other.txt", b"Dropped".to_vec());
        assert_eq!(app.session.document_id(), sent, "the page's document stays open");
        assert!(!app.ui.backstage && app.dialog_host.is_empty(), "nothing of the page's shows");
        assert!(app.session.can_undo(), "with what was typed in it");
    }

    #[test]
    fn a_page_that_keeps_the_files_leaves_the_rest_to_the_user() {
        let (mut app, sender) = window(true);
        let document = app.session.document_id();
        drop(&mut app, &sender, "scan.png", crate::paste_picture::png_from_rgba(4, 4, vec![200; 64]).unwrap());
        let pictures = app.session.run("arrange.selectionPane", &json!({})).unwrap();
        assert_eq!((pictures.as_array().map(Vec::len), app.session.document_id()), (Some(1), document), "a dropped picture goes in");
        for page in ["print", "options"] {
            app.run("ui.backstage", json!({"value": true, "page": page})).unwrap();
            assert!(app.ui.backstage && app.ui.backstage_page == page, "{page} opens");
            app.run("ui.backstage", json!({"value": false})).unwrap();
        }
        // The page's own calls (`window.wordcraft`) are not the user's.
        app.execute("file.rename", json!({"name": "Renamed"})).unwrap();
        assert!(app.title_stem().contains("Renamed"));
    }

    #[test]
    fn other_windows_keep_their_file_commands() {
        let (mut app, sender) = window(false);
        drop(&mut app, &sender, "Other.txt", b"Dropped".to_vec());
        assert!(app.title_stem().contains("Other"), "a dropped document opens");
        app.run("ui.backstage", json!({"value": true, "page": "export"})).unwrap();
        assert!(app.ui.backstage && app.tab_shown("File") && app.command_enabled("file.new"));
    }
}
