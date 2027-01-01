//! Selection must be current after a single parent render.

use ariadyne_ui::{Controlled, ui::*};
use dioxus::prelude::*;

#[test]
fn groups_follow_plain_and_reactive_values_in_one_render() {
    let mut dom = VirtualDom::new(|| {
        let selected = use_signal(|| true);
        provide_context(selected);
        let source = use_memo(move || selected().then(|| "one".to_string()));
        let tab = use_memo(move || if selected() { "one" } else { "two" }.to_string());
        rsx! {
            Tabs { value: tab,
                TabsList { TabsTrigger { value: "one", "One" } }
            }
            Tabs { value: tab(),
                TabsList { TabsTrigger { value: "one", "One" } }
            }
            RadioGroup { value: source(), RadioGroupItem { value: "one", "One" } }
            ToggleGroup { value: source(), ToggleGroupItem { value: "one", "One" } }
            RadioGroup { value: source, RadioGroupItem { value: "one", "One" } }
            ToggleGroup { value: source, ToggleGroupItem { value: "one", "One" } }
        }
    });
    dom.rebuild_in_place();
    let mut selected = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
    for active in [true, false, true] {
        dom.in_runtime(|| selected.set(active));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert_eq!(
            html.matches(r#"aria-selected="true""#).count(),
            2 * usize::from(active)
        );
        assert_eq!(
            html.matches(r#"aria-checked="true""#).count(),
            4 * usize::from(active)
        );
    }
}

#[test]
fn choice_groups_follow_owner_transitions_in_one_render() {
    type Owner = Controlled<Option<String>>;
    let mut dom = VirtualDom::new(|| {
        let prop = use_signal(Owner::uncontrolled);
        let source = use_signal(|| None::<String>);
        provide_context((prop, source));
        rsx! {
            RadioGroup { value: prop(), default_value: "one", RadioGroupItem { value: "one", "One" } }
            ToggleGroup { value: prop(), default_value: "one", ToggleGroupItem { value: "one", "One" } }
        }
    });
    dom.rebuild_in_place();
    let (mut prop, mut source) = dom.in_scope(
        ScopeId::APP,
        consume_context::<(Signal<Owner>, Signal<Option<String>>)>,
    );
    let linked = dom.in_scope(ScopeId::APP, || Owner::signal(source));
    for (owner, active) in [
        (linked.clone(), false),
        (linked, true),
        (Owner::Value(None), false),
        (Owner::Uncontrolled, true),
    ] {
        dom.in_runtime(|| {
            if matches!(owner, Owner::Signal(_)) {
                source.set(active.then(|| "one".to_string()));
            }
            prop.set(owner);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert_eq!(
            html.matches(r#"aria-checked="true""#).count(),
            2 * usize::from(active)
        );
    }
}
