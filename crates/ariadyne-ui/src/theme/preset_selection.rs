//! Remember a scoped presentation choice without freezing inherited palette or layout axes.

use super::{PresentationPreset, spec::is_valid_id};
use crate::motion::browser::store::storage;
use dioxus::prelude::*;

/// A local preset choice. Pass `preset` directly to [`ThemeScope`](super::ThemeScope).
#[derive(Clone, Copy)]
pub struct PresetSelection {
    /// Selected preset ID, or `None` while inheriting.
    pub id: Memo<Option<String>>,
    /// Application-defined overrides for this choice.
    pub preset: Memo<Option<PresentationPreset>>,
    /// Select a registered ID or pass `None` to clear the saved choice and inherit.
    pub select: Callback<Option<String>>,
}

fn lookup(
    id: String,
    resolve: fn(&str) -> Option<PresentationPreset>,
) -> Option<(String, PresentationPreset)> {
    if !is_valid_id(&id) {
        return None;
    }
    resolve(&id).map(|preset| (id, preset))
}

/// Remembers an application's named presentation preset in `ariadyne-preset:<scope>`.
///
/// Supply a stable scope name and a pure resolver at mount. IDs use the same lowercase
/// ASCII grammar as [`ThemeId`](super::ThemeId). Only the ID is saved, so changing a
/// preset's definition takes effect on the next mount. Removed or malformed IDs inherit.
/// SSR and the first client render inherit until storage is read after mount. If storage
/// is unavailable, changes still apply for this mount. Use a distinct name per workspace.
#[must_use]
pub fn use_persisted_preset(
    scope: &'static str,
    resolve: fn(&str) -> Option<PresentationPreset>,
) -> PresetSelection {
    let (scope, resolve) = use_hook(|| (scope, resolve));
    let mut choice = use_signal(|| None::<(String, PresentationPreset)>);
    use_effect(move || {
        if let Some(store) = storage()
            && let Ok(Some(id)) = store.get_item(&format!("ariadyne-preset:{scope}"))
            && let Some(saved) = lookup(id, resolve)
        {
            choice.set(Some(saved));
        }
    });
    let select = use_callback(move |id: Option<String>| {
        let next = match id {
            Some(id) => match lookup(id, resolve) {
                Some(valid) => Some(valid),
                None => return,
            },
            None => None,
        };
        if let Some(store) = storage() {
            let key = format!("ariadyne-preset:{scope}");
            let _ = match &next {
                Some((id, _)) => store.set_item(&key, id),
                None => store.remove_item(&key),
            };
        }
        choice.set(next);
    });
    PresetSelection {
        id: use_memo(move || choice.read().as_ref().map(|(id, _)| id.clone())),
        preset: use_memo(move || choice.read().as_ref().map(|(_, preset)| *preset)),
        select,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{surface::SurfaceStyle, theme::Density};

    #[test]
    fn accepts_only_valid_registered_names_and_resolves_current_geometry() {
        let dense = PresentationPreset::default()
            .with_density(Density::Compact)
            .with_surface(SurfaceStyle::cut_diagonal(6.0));
        let resolve = |id: &str| match id {
            "ops-1" | "bad id" => Some(
                PresentationPreset::default()
                    .with_density(Density::Compact)
                    .with_surface(SurfaceStyle::cut_diagonal(6.0)),
            ),
            _ => None,
        };
        assert_eq!(
            lookup("ops-1".into(), resolve),
            Some(("ops-1".into(), dense))
        );
        for id in ["", "bad id", "retired"] {
            assert_eq!(lookup(id.into(), resolve), None);
        }
    }
}
