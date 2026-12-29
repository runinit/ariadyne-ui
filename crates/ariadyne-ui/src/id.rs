//! Mount IDs shared by siblings, with an independent sequence for each render tree.

use dioxus::core::{provide_root_context, try_consume_context, use_hook};
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
struct InstanceIdCounter(Rc<Cell<usize>>);

/// Allocates once per mount in render order, starting at zero in each VirtualDom.
pub(crate) fn use_instance_uid() -> usize {
    use_hook(|| {
        let InstanceIdCounter(counter) = try_consume_context()
            .unwrap_or_else(|| provide_root_context(InstanceIdCounter(Rc::new(Cell::new(0)))));
        let n = counter.get();
        counter.set(n + 1);
        n
    })
}

/// Prefixes a mount's stable numeric ID for use in DOM attributes.
pub(crate) fn use_instance_id(prefix: &str) -> String {
    let n = use_instance_uid();
    format!("{prefix}-{n}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;

    #[component]
    fn Field() -> Element {
        let id = use_instance_id("field");
        rsx! { input { id } }
    }

    fn render() -> String {
        let mut dom = VirtualDom::new(|| rsx! { Field {} Field {} Field {} });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn repeated_ssr_starts_fresh() {
        assert_eq!(render(), render());
    }

    #[test]
    fn siblings_share_the_root_sequence() {
        let html = render();
        for n in 0..3 {
            assert_eq!(html.matches(&format!(r#"id="field-{n}""#)).count(), 1);
        }
    }
}
