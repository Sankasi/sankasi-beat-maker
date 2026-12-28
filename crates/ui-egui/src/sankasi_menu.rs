//! Sankasi OS: the whole menu goes to the desktop's top bar (craft::menu::sankasi), the window draws no menu row.
//! The rows are the catalog commands of the engine (`COMMANDS`, by their menu paths) plus the rows the in-window bar
//! makes of its own: the generators of the Add menu, File > Recent and the user's templates. Each pass the model is
//! laid out again, given the keymap and the command states, and written to the top bar only when it changed. A chosen
//! row comes back as a command and runs as the in-window row did.

use craft::keymap::CommandRef;
use craft::menu::{Gate, ItemRole, ItemState, LayoutOptions, MenuBar, MenuRole, Row, Target, apply_keymap, apply_state, desktop_layout, from_items};
use craft::ui::contract::Tracked;
use loopcraft_engine::{COMMANDS, prefs};
use serde_json::json;

use crate::LoopcraftApp;

pub(crate) const MENUS: [&str; 8] = ["File", "Edit", "Add", "Patterns", "View", "Options", "Tools", "Help"];
const APP_ID: &str = "sankasi-beat-maker";

fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for c in COMMANDS.iter() {
        if c.menu.is_empty() {
            continue;
        }
        let path: Vec<&str> = c.menu.split('/').collect();
        let Some((leaf, dirs)) = path.split_last() else { continue };
        rows.push(Row::new(dirs, CommandRef::new(c.id), (*leaf).to_owned()));
    }
    // The Add menu's generators: a new channel playing it.
    for kind in loopcraft_engine::workspace::visible_kinds().into_iter().filter(|k| k.is_generator()) {
        let command = CommandRef { id: "channel.add".into(), params: json!({"kind": kind.id()}) };
        rows.push(Row::new(&["Add"], command, crate::workspace::kind_label(kind).into_owned()));
    }
    // File > Open Recent.
    for (n, path) in prefs::recent_projects().into_iter().take(10).enumerate() {
        let name = std::path::Path::new(&path).file_name().map_or_else(|| path.clone(), |f| f.to_string_lossy().into_owned());
        let command = CommandRef { id: "file.recent".into(), params: json!({"index": n}) };
        rows.push(Row::new(&["File", "Open Recent"], command, name));
    }
    // The user's own templates.
    for name in loopcraft_engine::bounce::templates() {
        let command = CommandRef { id: "file.newFromTemplate".into(), params: json!({"template": name, "own": true}) };
        rows.push(Row::new(&["File", "New from template"], command, name));
    }
    rows
}

fn build() -> MenuBar {
    let mut bar = from_items(&MENUS, &rows());
    for (title, role) in [("File", MenuRole::File), ("Edit", MenuRole::Edit), ("View", MenuRole::View), ("Help", MenuRole::Help)] {
        bar.tag_menu(title, role);
    }
    bar.tag_item(&CommandRef::new("help.about"), ItemRole::About);
    bar.tag_item(&CommandRef::new("file.exit"), ItemRole::Quit);
    bar
}

/// Once per pass, before the input: keeps the top bar's menu current and runs the rows chosen in it.
pub(crate) fn sync(app: &mut LoopcraftApp, ctx: &egui::Context) {
    if !craft::menu::sankasi::in_sankasi_session() {
        return;
    }
    let mut fresh = Tracked::new(build());
    apply_keymap(&mut fresh, &app.keymap);
    let commands = app.commands.clone();
    apply_state(&mut fresh, |command| {
        let mut state = ItemState::default();
        if let Some(held) = commands.get(&CommandRef::new(command.id.clone())) {
            state.enabled = held.is_enabled();
            state.checked = held.is_checked();
            state.title = held.title_ref().map(|t| t.to_string());
        }
        state
    });
    if *fresh != *app.sankasi_bar {
        let built = (*fresh).clone();
        app.sankasi_bar.edit(|current| *current = built);
    }
    if app.native_menu.is_none() {
        app.native_menu = craft::menu::sankasi::install(ctx, &app.sankasi_bar, APP_ID);
    }
    let mut clicks = Vec::new();
    if let Some(native) = app.native_menu.as_mut() {
        native.poll(ctx);
        native.set_gate(Gate::default());
        let revision = app.sankasi_bar.revision();
        let bar = &app.sankasi_bar;
        native.sync_with(&(revision.source, revision.count), || desktop_layout(bar, Target::Linux, &LayoutOptions::new("Beat Maker")));
        clicks = native.take_clicks(ctx);
    }
    for command in clicks {
        let params = if command.params.is_object() { command.params.clone() } else { json!({}) };
        app.invoke_with(&command.id, params);
    }
}

/// Ctrl+Q (Cmd+Q) quits like File > Exit: unsaved work is asked about first.
/// egui's COMMAND is Super on Linux, so Ctrl must be checked too (BL11840).
pub(crate) fn quit_key(app: &mut LoopcraftApp, raw: &egui::RawInput) {
    let pressed = raw.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Q, pressed: true, modifiers, .. } if modifiers.ctrl || modifiers.command));
    if pressed {
        app.invoke("file.exit");
    }
}
