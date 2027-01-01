//! Keep each kind of overlay's portal settings local to that kind, even when nested.

use dioxus::prelude::*;
use std::marker::PhantomData;

#[derive(Clone)]
struct PortalContext<T> {
    force_mount: bool,
    _kind: PhantomData<fn() -> T>,
}

pub(super) fn use_portal<T: Clone + 'static>(force_mount: bool) {
    use_context_provider(|| PortalContext::<T> {
        force_mount,
        _kind: PhantomData,
    });
}

pub(super) fn use_force_mount<T: Clone + 'static>(prop: Option<bool>) -> bool {
    let inherited = try_use_context::<PortalContext<T>>();
    prop.unwrap_or_else(|| inherited.is_some_and(|portal| portal.force_mount))
}
