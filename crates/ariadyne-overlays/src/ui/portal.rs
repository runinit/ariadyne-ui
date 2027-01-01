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

/// Keep a closing surface mounted until its animation finishes. An old exit
/// must not remove a surface that has since reopened.
pub(super) fn use_overlay_presence(open: Memo<bool>, force_mount: bool) -> Option<Callback<()>> {
    let mut mounted = use_signal(|| force_mount || *open.peek());
    use_effect(move || {
        if (force_mount || open()) && !*mounted.peek() {
            mounted.set(true);
        }
    });
    let on_exit_complete = use_callback(move |()| {
        if !force_mount && !*open.peek() {
            mounted.set(false);
        }
    });
    (force_mount || open() || mounted()).then_some(on_exit_complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_exit_after_reopen_does_not_unmount_the_next_close() {
        let mut dom = VirtualDom::new(|| {
            let open = use_signal(|| true);
            let visible = use_memo(move || *open.read());
            let finish = use_overlay_presence(visible, false);
            provide_context((open, finish));
            rsx! {}
        });
        dom.rebuild_in_place();
        let controls = consume_context::<(Signal<bool>, Option<Callback<()>>)>;
        let (mut open, finish) = dom.in_scope(ScopeId::APP, controls);
        let finish = finish.unwrap();
        dom.in_runtime(|| {
            open.set(false);
            open.set(true);
            finish.call(());
            open.set(false);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dom.in_scope(ScopeId::APP, controls).1.is_some());
        dom.in_runtime(|| finish.call(()));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dom.in_scope(ScopeId::APP, controls).1.is_none());
    }
}
