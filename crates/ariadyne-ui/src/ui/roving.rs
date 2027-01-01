//! Live DOM navigation for single-tab-stop controls. Activation stays with the caller.

use super::Direction;
use dioxus::prelude::Key;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, NodeList};

#[derive(Clone, Copy)]
pub(super) enum Axis {
    Horizontal,
    Vertical,
    Both,
}

#[derive(Clone, Copy)]
pub(super) enum Group {
    Tabs,
    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    Accordion,
    Radio,
    Toggle,
}

enum Movement {
    First,
    Last,
    Next,
    Previous,
}

impl Group {
    fn selectors(self) -> (&'static str, &'static str) {
        match self {
            Self::Tabs => (
                r#"[data-slot="tabs-list"]"#,
                r#"[data-slot="tabs-trigger"]"#,
            ),
            Self::Accordion => (
                r#"[data-slot="accordion"]"#,
                r#"[data-slot="accordion-trigger"]"#,
            ),
            Self::Radio => (r#"[data-slot="radio-group"]"#, r#"[role="radio"]"#),
            Self::Toggle => (
                r#"[data-slot="toggle-group"]"#,
                r#"[data-slot="toggle-group-item"]"#,
            ),
        }
    }

    fn movement(self, key: &Key, axis: Axis, dir: Direction) -> Option<Movement> {
        use Movement::*;
        match key {
            Key::Home => Some(First),
            Key::End => Some(Last),
            Key::PageUp if matches!(self, Self::Tabs | Self::Toggle) => Some(First),
            Key::PageDown if matches!(self, Self::Tabs | Self::Toggle) => Some(Last),
            Key::ArrowDown if !matches!(axis, Axis::Horizontal) => Some(Next),
            Key::ArrowUp if !matches!(axis, Axis::Horizontal) => Some(Previous),
            Key::ArrowRight | Key::ArrowLeft if !matches!(axis, Axis::Vertical) => {
                let forward = matches!(key, Key::ArrowRight) != (dir == Direction::Rtl);
                Some(if forward { Next } else { Previous })
            }
            _ => None,
        }
    }

    fn owns(self, root: &HtmlElement, item: &HtmlElement) -> bool {
        item.closest(self.selectors().0)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root)))
    }

    fn disabled(self, item: &HtmlElement) -> bool {
        item.has_attribute("disabled")
            || match self {
                Self::Accordion => item
                    .get_attribute("data-disabled")
                    .is_some_and(|value| value != "false"),
                _ => item.has_attribute("data-disabled"),
            }
    }

    fn candidate(self, root: &HtmlElement, nodes: &NodeList, index: usize) -> Option<HtmlElement> {
        let item = nodes.item(index as u32)?.dyn_into::<HtmlElement>().ok()?;
        (self.owns(root, &item) && !self.disabled(&item)).then_some(item)
    }

    pub(super) fn enabled(self, root: &HtmlElement) -> Vec<HtmlElement> {
        let Ok(nodes) = root.query_selector_all(self.selectors().1) else {
            return Vec::new();
        };
        (0..nodes.length() as usize)
            .filter_map(|i| self.candidate(root, &nodes, i))
            .collect()
    }

    pub(super) fn target(
        self,
        root: &HtmlElement,
        current: &HtmlElement,
        key: &Key,
        axis: Axis,
        dir: Direction,
        wrap: bool,
    ) -> Option<HtmlElement> {
        let movement = self.movement(key, axis, dir)?;
        if !self.owns(root, current) || matches!(self, Self::Accordion) && self.disabled(current) {
            return None;
        }
        let nodes = root.query_selector_all(self.selectors().1).ok()?;
        let len = nodes.length() as usize;
        let index = (0..len).find(|&i| current.is_same_node(nodes.item(i as u32).as_ref()))?;
        movement.find(index, len, wrap, |i| self.candidate(root, &nodes, i))
    }

    #[cfg(test)]
    pub(super) fn next_index(
        self,
        current: usize,
        enabled: &[bool],
        key: Key,
        axis: Axis,
        dir: Direction,
        wrap: bool,
    ) -> Option<usize> {
        self.movement(&key, axis, dir)?
            .find(current, enabled.len(), wrap, |i| enabled[i].then_some(i))
    }
}

impl Movement {
    fn find<T>(
        self,
        current: usize,
        len: usize,
        wrap: bool,
        candidate: impl FnMut(usize) -> Option<T>,
    ) -> Option<T> {
        if current >= len {
            return None;
        }
        match self {
            Self::First => (0..len).find_map(candidate),
            Self::Last => (0..len).rev().find_map(candidate),
            Self::Next => (current + 1..len)
                .chain(0..if wrap { current + 1 } else { 0 })
                .find_map(candidate),
            Self::Previous => (0..current)
                .rev()
                .chain((if wrap { current } else { len }..len).rev())
                .find_map(candidate),
        }
    }
}
