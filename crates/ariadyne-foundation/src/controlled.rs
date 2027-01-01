//! Declare `#[props(default, into)] value: Controlled<T>`. Omit the prop for local
//! state, or pass a plain value, signal, memo or read signal directly in RSX.
//! For `Controlled<Option<String>>`, even `value: None::<String>` is controlled.

use dioxus::{core::SuperFrom, prelude::*};

/// Ownership of a component value. Only omitting the prop or explicitly passing
/// [`Controlled::Uncontrolled`] lets the component manage its own state.
#[derive(Clone, Default, PartialEq)]
pub enum Controlled<T: 'static> {
    /// Start from the component's default and store changes locally.
    #[default]
    Uncontrolled,
    /// Read the caller's reactive value directly.
    Signal(ReadSignal<T>),
    /// Use the value supplied on the caller's latest render.
    Value(T),
}

impl<T: 'static> Controlled<T> {
    /// Lets the component manage this value.
    #[must_use]
    pub const fn uncontrolled() -> Self {
        Self::Uncontrolled
    }

    /// Reads a caller-owned reactive value.
    #[must_use]
    pub fn signal(source: impl Into<ReadSignal<T>>) -> Self {
        Self::Signal(source.into())
    }

    /// Uses a caller-owned value, including an explicitly empty value.
    #[must_use]
    pub const fn value(value: T) -> Self {
        Self::Value(value)
    }

    /// Returns whether the caller owns the value.
    #[must_use]
    pub const fn is_controlled(&self) -> bool {
        !self.is_uncontrolled()
    }

    /// Returns whether the component owns the value.
    #[must_use]
    pub const fn is_uncontrolled(&self) -> bool {
        matches!(self, Self::Uncontrolled)
    }
}

impl<T: 'static> From<ReadSignal<T>> for Controlled<T> {
    fn from(source: ReadSignal<T>) -> Self {
        Self::Signal(source)
    }
}

impl<T: 'static> From<Signal<T>> for Controlled<T> {
    fn from(source: Signal<T>) -> Self {
        Self::signal(source)
    }
}

impl<T: PartialEq + 'static> From<Memo<T>> for Controlled<T> {
    fn from(source: Memo<T>) -> Self {
        Self::signal(source)
    }
}

impl<T: 'static> From<CopyValue<T>> for Controlled<T> {
    fn from(source: CopyValue<T>) -> Self {
        Self::signal(source)
    }
}

/// Keeps plain-value conversion separate from Dioxus's blanket `From` conversion.
#[doc(hidden)]
pub struct ControlledValueMarker<M>(std::marker::PhantomData<M>);

impl<U, O: SuperFrom<U, M> + 'static, M> SuperFrom<U, ControlledValueMarker<M>> for Controlled<O> {
    fn super_from(input: U) -> Self {
        Self::Value(O::super_from(input))
    }
}

/// Legacy controlled-or-uncontrolled helper for `ReadSignal<Option<T>>` props.
pub fn use_controlled<T: Clone + PartialEq + 'static>(
    prop: ReadSignal<Option<T>>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>) {
    let mut internal_value = use_signal(|| prop.cloned().unwrap_or(default));
    let value = use_memo(move || prop.cloned().unwrap_or_else(&*internal_value));

    let set_value = use_callback(move |next: T| {
        internal_value.set(next.clone());
        on_change.call(next);
    });

    (value, set_value)
}

/// Reads the caller's value while controlled. Only local state can be written here.
pub fn use_controlled_state<T: Clone + PartialEq + 'static>(
    controlled: Controlled<T>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>) {
    let mut prop_sync = use_signal(|| controlled.clone());
    if *prop_sync.peek() != controlled {
        prop_sync.set(controlled);
    }
    let mut internal = use_signal(|| default);
    let value = use_memo(move || match &*prop_sync.read() {
        Controlled::Uncontrolled => internal(),
        Controlled::Signal(source) => source(),
        Controlled::Value(value) => value.clone(),
    });
    let set = use_callback(move |next: T| {
        if prop_sync.peek().is_uncontrolled() {
            internal.set(next.clone());
        }
        on_change.call(next);
    });
    (value, set)
}

/// Also restores the initial default on form reset, only for uncontrolled inputs.
pub fn use_controlled_resettable<T: Clone + PartialEq + 'static>(
    controlled: Controlled<T>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>, Callback<()>) {
    let uncontrolled = controlled.is_uncontrolled();
    let initial = use_hook(|| default.clone());
    let (value, set) = use_controlled_state(controlled, default, on_change);
    let reset = use_callback(move |()| {
        if uncontrolled {
            set.call(initial.clone());
        }
    });
    (value, set, reset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn Probe(
        #[props(default, into)] open: Controlled<bool>,
        #[props(default, into)] text: Controlled<String>,
        #[props(default, into)] choice: Controlled<Option<String>>,
    ) -> Element {
        let local = open.is_uncontrolled();
        let (open, _) = use_controlled_state(open, true, Callback::default());
        let (text, _) = use_controlled_state(text, "local".into(), Callback::default());
        let (choice, _) = use_controlled_state(choice, Some("local".into()), Callback::default());
        let state = format!(
            "{local}/{}/{}/{}",
            open(),
            text(),
            choice().unwrap_or_default()
        );
        rsx! { span { "{state}" } }
    }

    #[test]
    fn props_accept_omission_reactive_sources_and_plain_values() {
        let mut dom = VirtualDom::new(|| {
            let open = use_signal(|| false);
            let text = use_signal(String::new);
            let choice = use_signal(|| None::<String>);
            let open_memo = use_memo(move || open.cloned());
            let text_memo = use_memo(move || text.cloned());
            let choice_memo = use_memo(move || choice.cloned());
            let read = ReadSignal::from(open);
            let copy = use_hook(|| CopyValue::new(false));
            let borrowed = String::from("hello");
            rsx! {
                Probe {}
                Probe { open: Controlled::Uncontrolled }
                Probe { open, text, choice }
                Probe { open: open_memo, text: text_memo, choice: choice_memo }
                Probe { open: read, text: "", choice: None::<String> }
                Probe { open: copy, text: "", choice: None }
                Probe { open: true, text: "hello", choice: Some("daily".to_string()) }
                Probe { open: false, text: borrowed.as_str(), choice: "daily" }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("true/true/local/local").count(), 2, "{html}");
        assert_eq!(html.matches("false/false//").count(), 4, "{html}");
        assert!(html.contains("false/true/hello/daily"), "{html}");
        assert!(html.contains("false/false/hello/daily"), "{html}");
    }

    fn check_controlled<T: Clone + PartialEq + std::fmt::Debug + 'static>(empty: T, next: T) {
        for reactive in [false, true] {
            let mut dom = VirtualDom::new_with_props(
                |(empty, default, reactive): (T, T, bool)| {
                    let source = use_signal(|| empty.clone());
                    let prop = if reactive {
                        Controlled::signal(source)
                    } else {
                        Controlled::value(empty)
                    };
                    let mut calls = use_signal(Vec::<T>::new);
                    let changed = use_callback(move |value| calls.write().push(value));
                    let controls = use_controlled_resettable(prop, default, changed);
                    provide_context((controls, calls));
                    rsx! {}
                },
                (empty.clone(), next.clone(), reactive),
            );
            dom.rebuild_in_place();
            type Controls<T> = ((Memo<T>, Callback<T>, Callback<()>), Signal<Vec<T>>);
            let ((value, set, reset), calls) =
                dom.in_scope(ScopeId::APP, consume_context::<Controls<T>>);
            dom.in_runtime(|| {
                assert_eq!(value(), empty);
                set.call(next.clone());
                assert_eq!(value(), empty);
                reset.call(());
                assert_eq!(value(), empty);
                assert_eq!(&*calls.peek(), std::slice::from_ref(&next));
            });
        }
    }

    #[test]
    fn controlled_empty_never_falls_back_or_resets() {
        check_controlled(None, Some(String::from("next")));
        check_controlled(String::new(), String::from("next"));
        check_controlled(false, true);
        check_controlled(vec![], vec![1]);
    }

    #[test]
    fn prop_changes_preserve_local_state_across_controlled_updates() {
        let mut dom = VirtualDom::new(|| {
            let prop = use_signal(Controlled::<i32>::uncontrolled);
            let (value, set, reset) = use_controlled_resettable(prop(), 1, Callback::default());
            use_context_provider(|| (prop, set, reset));
            rsx! { span { "{value}" } }
        });
        dom.rebuild_in_place();
        type Controls = (Signal<Controlled<i32>>, Callback<i32>, Callback<()>);
        let (mut prop, set, reset) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_runtime(|| {
            set.call(2);
            prop.set(Controlled::value(3));
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains(">3<"));
        dom.in_runtime(|| {
            set.call(4);
            reset.call(());
            prop.set(Controlled::Uncontrolled);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains(">2<"));
    }

    #[test]
    fn uncontrolled_change_and_reset_notify_and_update() {
        let mut dom = VirtualDom::new(|| {
            let mut calls = use_signal(Vec::new);
            let changed = use_callback(move |value: bool| calls.write().push(value));
            let controls = use_controlled_resettable(Controlled::uncontrolled(), true, changed);
            provide_context((controls, calls));
            rsx! {}
        });
        dom.rebuild_in_place();
        type Controls = (
            (Memo<bool>, Callback<bool>, Callback<()>),
            Signal<Vec<bool>>,
        );
        let ((value, set, reset), calls) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_runtime(|| {
            assert!(value());
            set.call(false);
            assert!(!value());
            reset.call(());
            assert!(value());
            assert_eq!(&*calls.peek(), &[false, true]);
        });
    }

    #[test]
    fn use_controlled_supports_uncontrolled_and_controlled_option_signals() {
        let mut dom = VirtualDom::new(|| {
            let prop = use_signal(|| None::<String>);
            let mut calls = use_signal(Vec::<String>::new);
            let on_change = use_callback(move |next: String| calls.write().push(next));
            let (value, set_value) = use_controlled(prop.into(), "init".to_string(), on_change);
            provide_context((prop, value, set_value, calls));
            rsx! {}
        });
        dom.rebuild_in_place();
        type State = (
            Signal<Option<String>>,
            Memo<String>,
            Callback<String>,
            Signal<Vec<String>>,
        );
        let (mut prop, value, set_value, calls) =
            dom.in_scope(ScopeId::APP, consume_context::<State>);
        dom.in_runtime(|| {
            assert_eq!(value(), "init");
            set_value.call("local".to_string());
            assert_eq!(value(), "local");
            prop.set(Some("external".to_string()));
            assert_eq!(value(), "external");
            set_value.call("requested".to_string());
            assert_eq!(value(), "external");
            assert_eq!(
                &*calls.peek(),
                &["local".to_string(), "requested".to_string()]
            );
        });
    }
}
