//! Non-macro typed form state engine with SSR-safe focus helpers.
//!
//! Provides pure, testable state types ([`FormFieldSpec`], [`FieldState`], [`FormState`],
//! [`FormSubmitOutcome`]) together with the Dioxus hook [`use_form_state`], its copyable
//! [`FormHandle`], and [`focus_first_invalid`].

use dioxus::prelude::*;

/// Static configuration for a single field registered in a [`FormState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormFieldSpec {
    /// Stable field identifier (also intended as the DOM `id` for focus links).
    pub id: String,
    /// Human-readable label shown in forms and error summaries.
    pub label: String,
    /// Baseline raw value restored on [`FormState::reset`].
    pub initial: String,
    /// Whether callers consider the field required.
    pub required: bool,
    /// Whether the field starts disabled and excluded from validation.
    pub disabled: bool,
}

impl FormFieldSpec {
    /// Creates a field specification with an empty initial value, optional, and enabled.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            initial: String::new(),
            required: false,
            disabled: false,
        }
    }

    /// Sets the baseline initial raw value (preserved verbatim, including leading zeros).
    #[must_use]
    pub fn with_initial(mut self, initial: impl Into<String>) -> Self {
        self.initial = initial.into();
        self
    }

    /// Sets whether the field is marked required.
    #[must_use]
    pub const fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets whether the field starts disabled.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Snapshot of a single field managed by [`FormState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldState {
    /// Stable field identifier (also intended as the DOM `id` for focus links).
    pub id: String,
    /// Human-readable label shown in error summaries and UI labels.
    pub label: String,
    /// Current raw text value, preserved verbatim (for example `"00123"`).
    pub raw: String,
    /// Baseline raw value used for dirty checks and [`FormState::reset`].
    pub initial: String,
    /// Whether the field has been interacted with or validated.
    pub touched: bool,
    /// Whether [`Self::raw`] differs from [`Self::initial`].
    pub dirty: bool,
    /// Whether the field is disabled and excluded from validation and error reporting.
    pub disabled: bool,
    /// Active client-side validation error, if any.
    pub client_error: Option<String>,
    /// Active server-side rejection error, if any.
    pub server_error: Option<String>,
}

impl FieldState {
    /// Creates a clean, enabled field whose `raw` and `initial` values both equal `initial`.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: impl Into<String>,
    ) -> Self {
        let initial = initial.into();
        Self {
            id: id.into(),
            label: label.into(),
            raw: initial.clone(),
            initial,
            touched: false,
            dirty: false,
            disabled: false,
            client_error: None,
            server_error: None,
        }
    }

    /// Returns the active validation message for this field, if any.
    ///
    /// Disabled fields always return `None`. For enabled fields, [`Self::client_error`] takes
    /// precedence over [`Self::server_error`] so immediate client validation feedback is shown
    /// before any retained server rejection.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        if self.disabled {
            return None;
        }
        self.client_error
            .as_deref()
            .or(self.server_error.as_deref())
    }

    /// Returns `true` when the field is disabled or has no active client or server error.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.error().is_none()
    }

    /// Returns `None` for empty or whitespace-only input, otherwise returns [`Self::raw`]
    /// verbatim (preserving leading zeros such as `"00123"` and surrounding characters).
    #[must_use]
    pub fn optional_value(&self) -> Option<&str> {
        if self.raw.trim().is_empty() {
            None
        } else {
            Some(self.raw.as_str())
        }
    }
}

impl From<FormFieldSpec> for FieldState {
    fn from(spec: FormFieldSpec) -> Self {
        let mut field = Self::new(spec.id, spec.label, spec.initial);
        field.disabled = spec.disabled;
        field
    }
}

/// Outcome of validating and submitting a form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormSubmitOutcome<T> {
    /// Validation and submission succeeded with the produced value.
    Submitted(T),
    /// Client-side validation failed before submission began.
    Invalid,
    /// Server rejected the submission with `(field_id, message)` error pairs.
    Rejected(Vec<(String, String)>),
    /// Submission was ignored because another submission was already in flight.
    DuplicateBlocked,
}

/// Pure, order-preserving form state store backing [`use_form_state`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormState {
    fields: Vec<FieldState>,
    required: Vec<bool>,
    /// Whether a submission request is currently in flight.
    pub is_submitting: bool,
    /// Total number of accepted submissions started via [`Self::begin_submit`].
    pub submit_count: u64,
    /// Total number of duplicate submissions blocked while [`Self::is_submitting`] was `true`.
    pub blocked_duplicates: u64,
}

impl FormState {
    /// Creates a new form state store preserving the order of `specs`.
    #[must_use]
    pub fn new(specs: Vec<FormFieldSpec>) -> Self {
        let mut fields = Vec::with_capacity(specs.len());
        let mut required = Vec::with_capacity(specs.len());
        for spec in specs {
            required.push(spec.required);
            fields.push(FieldState::from(spec));
        }
        Self {
            fields,
            required,
            is_submitting: false,
            submit_count: 0,
            blocked_duplicates: 0,
        }
    }

    /// Returns all fields in registration order.
    #[must_use]
    pub fn fields(&self) -> &[FieldState] {
        &self.fields
    }

    /// Looks up the first field matching `id`.
    #[must_use]
    pub fn field(&self, id: &str) -> Option<&FieldState> {
        self.fields.iter().find(|field| field.id == id)
    }

    /// Returns whether the first field matching `id` was declared required.
    #[must_use]
    pub fn is_required(&self, id: &str) -> bool {
        self.fields
            .iter()
            .position(|field| field.id == id)
            .and_then(|idx| self.required.get(idx).copied())
            .unwrap_or(false)
    }

    /// Returns the raw string for `id`, or `""` if the field is unknown.
    #[must_use]
    pub fn raw(&self, id: &str) -> &str {
        self.field(id).map_or("", |field| field.raw.as_str())
    }

    /// Returns [`FieldState::optional_value`] for `id`, or `None` if unknown or blank.
    #[must_use]
    pub fn optional_value(&self, id: &str) -> Option<&str> {
        self.field(id).and_then(FieldState::optional_value)
    }

    /// Updates a field's raw value, recomputes `dirty`, and clears that field's `server_error`.
    ///
    /// Unknown IDs and disabled fields are ignored so disabled inputs cannot be edited
    /// programmatically while all other field edits and errors remain intact.
    pub fn set_raw(&mut self, id: &str, value: impl Into<String>) {
        let Some(field) = self.fields.iter_mut().find(|field| field.id == id) else {
            return;
        };
        if field.disabled {
            return;
        }
        field.raw = value.into();
        field.dirty = field.raw != field.initial;
        field.server_error = None;
    }

    /// Sets the `touched` flag for `id`, ignoring unknown IDs.
    pub fn set_touched(&mut self, id: &str, touched: bool) {
        if let Some(field) = self.fields.iter_mut().find(|field| field.id == id) {
            field.touched = touched;
        }
    }

    /// Enables or disables `id`, clearing active errors when disabling so disabled fields never
    /// block submission.
    pub fn set_disabled(&mut self, id: &str, disabled: bool) {
        let Some(field) = self.fields.iter_mut().find(|field| field.id == id) else {
            return;
        };
        field.disabled = disabled;
        if disabled {
            field.client_error = None;
            field.server_error = None;
        }
    }

    /// Attaches or clears a client-side validation error for `id`.
    ///
    /// Unknown IDs and disabled fields are ignored.
    pub fn set_client_error(&mut self, id: &str, error: Option<String>) {
        let Some(field) = self.fields.iter_mut().find(|field| field.id == id) else {
            return;
        };
        if !field.disabled {
            field.client_error = error;
        }
    }

    /// Clears `client_error` on every field.
    pub fn clear_client_errors(&mut self) {
        for field in &mut self.fields {
            field.client_error = None;
        }
    }

    /// Clears `server_error` on every field.
    pub fn clear_server_errors(&mut self) {
        for field in &mut self.fields {
            field.server_error = None;
        }
    }

    /// Ends an in-flight submission and attaches server errors to matching non-disabled fields.
    ///
    /// Every field's `raw`, `initial`, `dirty`, and `client_error` state is preserved intact.
    /// Matching non-disabled fields are marked `touched = true` so inline errors render right away.
    /// Unknown IDs and disabled fields are ignored.
    pub fn apply_server_errors(&mut self, errors: impl IntoIterator<Item = (String, String)>) {
        self.is_submitting = false;
        for (id, message) in errors {
            let Some(field) = self.fields.iter_mut().find(|field| field.id == id) else {
                continue;
            };
            if !field.disabled {
                field.touched = true;
                field.server_error = Some(message);
            }
        }
    }

    /// Validates every non-disabled field with `validator` in field order.
    ///
    /// Disabled fields are skipped. Every validated field is marked `touched = true` and has its
    /// `client_error` replaced with `validator`'s result. Returns `true` iff `validator` returned
    /// `None` for all non-disabled fields (independent of any retained `server_error`, which
    /// callers inspect via [`Self::errors`] or [`Self::first_invalid_id`]).
    pub fn validate_with<F>(&mut self, mut validator: F) -> bool
    where
        F: FnMut(&FieldState) -> Option<String>,
    {
        let mut all_valid = true;
        for field in &mut self.fields {
            if field.disabled {
                continue;
            }
            field.touched = true;
            let error = validator(field);
            if error.is_some() {
                all_valid = false;
            }
            field.client_error = error;
        }
        all_valid
    }

    /// Begins a submission if none is currently active.
    ///
    /// Returns `false` and increments [`Self::blocked_duplicates`] when [`Self::is_submitting`]
    /// is already `true`. Otherwise sets [`Self::is_submitting`] to `true`, increments
    /// [`Self::submit_count`], and returns `true`.
    pub fn begin_submit(&mut self) -> bool {
        if self.is_submitting {
            self.blocked_duplicates = self.blocked_duplicates.saturating_add(1);
            return false;
        }
        self.is_submitting = true;
        self.submit_count = self.submit_count.saturating_add(1);
        true
    }

    /// Marks the active submission as finished.
    pub fn finish_submit(&mut self) {
        self.is_submitting = false;
    }

    /// Restores every field to its `initial` value and clears interaction, error, and submitting
    /// flags.
    pub fn reset(&mut self) {
        self.is_submitting = false;
        for field in &mut self.fields {
            field.raw.clone_from(&field.initial);
            field.touched = false;
            field.dirty = false;
            field.client_error = None;
            field.server_error = None;
        }
    }

    /// Returns active `(field_id, label, message)` error tuples for non-disabled fields in order.
    #[must_use]
    pub fn errors(&self) -> Vec<(String, String, String)> {
        self.fields
            .iter()
            .filter_map(|field| {
                field
                    .error()
                    .map(|msg| (field.id.clone(), field.label.clone(), msg.to_string()))
            })
            .collect()
    }

    /// Returns the ID of the first non-disabled field with an active client or server error.
    #[must_use]
    pub fn first_invalid_id(&self) -> Option<&str> {
        self.fields
            .iter()
            .find(|field| !field.disabled && field.error().is_some())
            .map(|field| field.id.as_str())
    }

    /// Returns `true` if any field differs from its `initial` value.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.fields.iter().any(|field| field.dirty)
    }
}

/// Moves keyboard focus to the DOM element matching [`FormState::first_invalid_id`].
///
/// Always returns `false` outside `wasm32` targets so SSR and native tests can call it safely.
pub fn focus_first_invalid(state: &FormState) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let Some(id) = state.first_invalid_id() else {
            return false;
        };
        let Some(el) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(id))
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return false;
        };
        el.focus().is_ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = state;
        false
    }
}

/// Copyable reactive handle wrapping a `Signal<FormState>` returned by [`use_form_state`].
#[derive(Clone, Copy, PartialEq)]
pub struct FormHandle {
    state: Signal<FormState>,
}

impl FormHandle {
    /// Returns a cloned snapshot of the current [`FormState`] and subscribes the caller.
    #[must_use]
    pub fn state(self) -> FormState {
        self.state.cloned()
    }

    /// Updates a field's raw value, clears that field's server error, and updates `dirty`.
    pub fn set_value(self, id: &str, value: impl Into<String>) {
        let mut state = self.state;
        state.write().set_raw(id, value);
    }

    /// Sets a field's `touched` flag.
    pub fn touch(self, id: &str, touched: bool) {
        let mut state = self.state;
        state.write().set_touched(id, touched);
    }

    /// Validates all non-disabled fields using `validator`.
    pub fn validate_with<F>(self, validator: F) -> bool
    where
        F: FnMut(&FieldState) -> Option<String>,
    {
        let mut state = self.state;
        state.write().validate_with(validator)
    }

    /// Begins a submission unless one is already in flight.
    pub fn begin_submit(self) -> bool {
        let mut state = self.state;
        state.write().begin_submit()
    }

    /// Ends the active submission.
    pub fn finish_submit(self) {
        let mut state = self.state;
        state.write().finish_submit();
    }

    /// Ends submission and attaches server errors while keeping user edits intact.
    pub fn apply_server_errors(self, errors: impl IntoIterator<Item = (String, String)>) {
        let mut state = self.state;
        state.write().apply_server_errors(errors);
    }

    /// Restores every field to its initial value and clears errors, touched, dirty, and submitting.
    pub fn reset(self) {
        let mut state = self.state;
        state.write().reset();
    }

    /// Returns the ID of the first invalid non-disabled field, if any.
    #[must_use]
    pub fn first_invalid_id(self) -> Option<String> {
        self.state.read().first_invalid_id().map(str::to_string)
    }

    /// Returns `true` if any field is currently dirty.
    #[must_use]
    pub fn is_dirty(self) -> bool {
        self.state.read().is_dirty()
    }

    /// Returns `true` while a submission is currently in flight.
    #[must_use]
    pub fn is_submitting(self) -> bool {
        self.state.read().is_submitting
    }
}

/// Initializes a reactive [`FormHandle`] from field specifications computed once on mount.
#[must_use]
pub fn use_form_state(specs: impl FnOnce() -> Vec<FormFieldSpec>) -> FormHandle {
    let state = use_signal(|| FormState::new(specs()));
    FormHandle { state }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_specs() -> Vec<FormFieldSpec> {
        vec![
            FormFieldSpec::new("name", "Full name").required(true),
            FormFieldSpec::new("postal", "Postal code")
                .with_initial("00123")
                .required(true),
            FormFieldSpec::new("note", "Delivery note"),
            FormFieldSpec::new("legacy-code", "Legacy code")
                .with_initial("N/A")
                .disabled(true),
        ]
    }

    #[test]
    fn two_step_validation_preserves_leading_zeros_and_submits() {
        let mut form = FormState::new(sample_specs());
        assert_eq!(form.raw("postal"), "00123");
        assert_eq!(form.optional_value("postal"), Some("00123"));
        assert_eq!(form.optional_value("note"), None);
        assert!(form.is_required("name"));
        assert!(!form.is_required("note"));

        // Step 1 valid.
        form.set_raw("name", "Ada Lovelace");
        let step1_ok = form.validate_with(|field| {
            if field.id == "name" && field.optional_value().is_none() {
                Some("Enter your name.".to_string())
            } else {
                None
            }
        });
        assert!(step1_ok);
        assert_eq!(form.first_invalid_id(), None);

        // Step 2 invalid: postal cleared while note holds whitespace-only text.
        form.set_raw("postal", "");
        form.set_raw("note", "   \t");
        assert_eq!(form.optional_value("note"), None);
        let step2_ok = form.validate_with(|field| match field.id.as_str() {
            "postal" if field.optional_value().is_none() => Some("Postal code required.".into()),
            _ => None,
        });
        assert!(!step2_ok);
        assert_eq!(form.first_invalid_id(), Some("postal"));
        assert_eq!(
            form.errors(),
            vec![(
                "postal".to_string(),
                "Postal code".to_string(),
                "Postal code required.".to_string(),
            )]
        );

        // Fix postal code preserving leading zeros, then submit.
        form.set_raw("postal", "00123");
        assert!(form.validate_with(|field| {
            if field.id == "postal" && field.raw.len() != 5 {
                Some("Must be 5 digits.".into())
            } else {
                None
            }
        }));
        assert!(form.begin_submit());
        let outcome = FormSubmitOutcome::Submitted(form.raw("postal").to_string());
        form.finish_submit();
        assert_eq!(outcome, FormSubmitOutcome::Submitted("00123".to_string()));
        assert_eq!(form.optional_value("postal"), Some("00123"));
        assert_eq!(form.optional_value("note"), None);
    }

    #[test]
    fn optional_value_distinguishes_blank_from_verbatim_raw_text() {
        let mut field = FieldState::new("note", "Note", "");
        assert_eq!(field.optional_value(), None);

        field.raw = "  \n\t ".to_string();
        assert_eq!(field.optional_value(), None);

        field.raw = " 00123 ".to_string();
        assert_eq!(field.optional_value(), Some(" 00123 "));

        field.raw = "00123".to_string();
        assert_eq!(field.optional_value(), Some("00123"));
        assert!(field.is_valid());
    }

    #[test]
    fn rejected_server_save_preserves_edits_and_reports_first_invalid_id() {
        let mut form = FormState::new(sample_specs());
        form.set_raw("name", "Grace Hopper");
        form.set_raw("postal", "00999");
        form.set_raw("note", "Ring bell");
        assert!(form.begin_submit());

        let rejected = vec![
            (
                "postal".to_string(),
                "Postal code not serviced.".to_string(),
            ),
            ("note".to_string(), "Note exceeds limit.".to_string()),
            ("legacy-code".to_string(), "Should be ignored.".to_string()),
            ("unknown".to_string(), "Should be ignored.".to_string()),
        ];
        let outcome: FormSubmitOutcome<()> = FormSubmitOutcome::Rejected(rejected.clone());
        assert!(matches!(outcome, FormSubmitOutcome::Rejected(_)));

        form.apply_server_errors(rejected);
        assert!(!form.is_submitting);
        assert_eq!(form.raw("name"), "Grace Hopper");
        assert_eq!(form.raw("postal"), "00999");
        assert_eq!(form.raw("note"), "Ring bell");
        assert_eq!(form.first_invalid_id(), Some("postal"));

        // Editing postal clears only postal's server error; note keeps its edit and error.
        form.set_raw("postal", "00123");
        assert_eq!(form.raw("postal"), "00123");
        assert_eq!(form.raw("note"), "Ring bell");
        assert_eq!(form.first_invalid_id(), Some("note"));

        // Client error takes precedence over server error on the same field.
        form.set_client_error("note", Some("Client rule failed.".to_string()));
        assert_eq!(
            form.field("note").and_then(FieldState::error),
            Some("Client rule failed.")
        );
        form.clear_client_errors();
        assert_eq!(
            form.field("note").and_then(FieldState::error),
            Some("Note exceeds limit.")
        );
        form.clear_server_errors();
        assert_eq!(form.first_invalid_id(), None);
    }

    #[test]
    fn disabled_fields_are_skipped_and_cleared_when_disabled() {
        let mut form = FormState::new(sample_specs());
        form.set_raw("legacy-code", "CHANGED");
        assert_eq!(form.raw("legacy-code"), "N/A");
        form.set_client_error("legacy-code", Some("Blocked".into()));
        assert!(form.field("legacy-code").is_some_and(FieldState::is_valid));

        let mut visited = Vec::new();
        assert!(form.validate_with(|field| {
            visited.push(field.id.clone());
            None
        }));
        assert_eq!(visited, vec!["name", "postal", "note"]);
        assert!(
            form.field("legacy-code")
                .is_some_and(|field| !field.touched)
        );

        // Disabling an invalid field clears its active errors immediately.
        form.set_client_error("name", Some("Required.".into()));
        form.apply_server_errors(vec![("name".into(), "Server rejected.".into())]);
        assert_eq!(form.first_invalid_id(), Some("name"));
        form.set_disabled("name", true);
        assert_eq!(form.first_invalid_id(), None);
        assert!(form.errors().is_empty());
        assert!(form.field("name").is_some_and(|field| {
            field.client_error.is_none() && field.server_error.is_none() && field.error().is_none()
        }));
    }

    #[test]
    fn duplicate_submit_is_blocked_and_reset_clears_draft_state() {
        let mut form = FormState::new(sample_specs());
        form.set_raw("name", "Alan Turing");
        form.set_raw("postal", "00420");
        form.set_touched("name", true);
        form.set_client_error("name", Some("Check spelling.".into()));
        assert!(form.is_dirty());

        assert!(form.begin_submit());
        assert!(!form.begin_submit());
        assert_eq!(form.submit_count, 1);
        assert_eq!(form.blocked_duplicates, 1);
        assert!(form.is_submitting);

        form.reset();
        assert!(!form.is_submitting);
        assert!(!form.is_dirty());
        assert_eq!(form.raw("name"), "");
        assert_eq!(form.raw("postal"), "00123");
        assert_eq!(form.first_invalid_id(), None);
        assert!(form.field("name").is_some_and(|field| {
            !field.touched && !field.dirty && field.client_error.is_none()
        }));

        // After reset cleared is_submitting, submitting is permitted again.
        assert!(form.begin_submit());
        assert_eq!(form.submit_count, 2);
        form.finish_submit();
        assert!(!form.is_submitting);
        assert!(!focus_first_invalid(&form));
    }

    #[test]
    fn use_form_state_handle_updates_reactively_and_focus_returns_false_on_native() {
        let mut dom = VirtualDom::new(|| {
            let handle = use_form_state(sample_specs);
            use_context_provider(|| handle);
            let snapshot = handle.state();
            let postal = snapshot.raw("postal").to_string();
            let first = snapshot.first_invalid_id().unwrap_or("none").to_string();
            rsx! { span { "{postal}|{first}" } }
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("00123|none"));

        let handle = dom.in_scope(ScopeId::APP, consume_context::<FormHandle>);
        dom.in_runtime(|| {
            assert!(!handle.is_dirty());
            assert!(!handle.is_submitting());
            handle.set_value("postal", "00555");
            handle.touch("postal", true);
            assert!(handle.is_dirty());
            assert!(handle.begin_submit());
            assert!(handle.is_submitting());
            assert!(!handle.begin_submit());
            handle.apply_server_errors(vec![("postal".into(), "Invalid zip.".into())]);
            assert!(!handle.is_submitting());
            assert_eq!(handle.first_invalid_id().as_deref(), Some("postal"));
            assert!(!focus_first_invalid(&handle.state()));
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains("00555|postal"));

        dom.in_runtime(|| {
            handle.reset();
            assert!(!handle.is_dirty());
            assert_eq!(handle.first_invalid_id(), None);
            assert!(handle.validate_with(|_| None));
            assert!(handle.begin_submit());
            handle.finish_submit();
            assert!(!handle.is_submitting());
        });
    }
}
