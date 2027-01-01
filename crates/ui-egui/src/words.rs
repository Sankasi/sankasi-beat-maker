//! The welcome window's words, English by default. A translation catalog
//! (`craft-i18n`) supplies another language by id; a missing one falls back
//! to the English here, so the window always has text.

craft::ui::words! {
    /// The welcome window's words.
    #[non_exhaustive]
    pub struct WelcomeWords {
        start_title: "welcome.startTitle" = "START";
        recent_title: "welcome.recentTitle" = "RECENT";
        demos_title: "welcome.demosTitle" = "DEMO SONGS";
        new_empty_project: "welcome.newEmptyProject" = "New empty project";
        open: "welcome.open" = "Open…";
        no_longer_there: "welcome.noLongerThere" = "no longer there";
        empty: "welcome.empty" = "Nothing opened or saved yet";
        show_on_start: "welcome.showOnStart" = "Show welcome on start";
        show_on_start_hint: "welcome.showOnStartHint" = "Show this window when Beat Maker starts without a project";
    }
}
