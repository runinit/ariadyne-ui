//! The user's motion settings, for a settings panel. They are kept in `localStorage` and take
//! effect at once. Outside a browser there is nothing to change and the defaults hold.

use super::{
    browser::store::{self, Page},
    hooks::BROWSER,
    settings::{
        FlowSettings, MorphCategory, MorphProfile, MotionSettings, ProfileError, Settings, Store,
    },
};

fn page<R>(f: impl FnOnce(&Store<Page>) -> R) -> Option<R> {
    BROWSER.then(|| store::with(f))
}

/// The settings in force.
pub fn settings() -> Settings {
    page(|store| (*store.snapshot()).clone()).unwrap_or_default()
}

/// Changes whether things move.
pub fn update_motion(change: impl FnOnce(&mut MotionSettings)) {
    page(|store| store.update_motion(change));
}

/// Switches morphing outlines on or off for one kind of element.
pub fn set_category(category: MorphCategory, on: bool) {
    page(|store| store.set_category(category, on));
}

/// Changes how selections travel and how fast everything moves.
pub fn update_flow(change: impl FnOnce(&mut FlowSettings)) {
    page(|store| store.update_flow(change));
}

/// Changes how outlines bend.
pub fn update_profile(change: impl FnOnce(&mut MorphProfile)) {
    page(|store| store.update_profile(change));
}

/// Goes back to the outlines the library ships with.
pub fn reset_profile() {
    page(Store::reset_profile);
}

/// The outline settings as JSON.
pub fn export_profile() -> String {
    page(Store::export_profile).unwrap_or_default()
}

/// Takes over what [`export_profile`] wrote, here or in upstream's own panel.
pub fn import_profile(json: &str) -> Result<(), ProfileError> {
    page(|store| store.import_profile(json)).unwrap_or(Ok(()))
}
