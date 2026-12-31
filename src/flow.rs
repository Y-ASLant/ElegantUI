//! Host-owned editing and asynchronous data. No global task lists or I/O.
use crate::kit::{AnyElement, IntoElement};
use std::sync::Arc;

mod pages;
pub use pages::{PageError, PageRequest, PagedResource};

/// A validation message keyed by the same stable ID as its field.
/// Preserve input while showing errors in the order supplied by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

/// Edit a draft, validate it, and commit only after persistence succeeds.
/// Store this in a view alongside the corresponding input entities.
#[derive(Clone, Debug)]
pub struct FormModel<T> {
    saved: T,
    draft: T,
    errors: Vec<FieldError>,
    validation: Validation,
    submitting: bool,
}

#[derive(Debug, Default)]
struct Validation {
    pending: Option<Arc<()>>,
    errors: Vec<FieldError>,
}

impl Clone for Validation {
    fn clone(&self) -> Self {
        // Copy settled errors, but never keep another view's request alive.
        Self {
            pending: None,
            errors: self.errors.clone(),
        }
    }
}

impl<T: Clone> FormModel<T> {
    pub fn new(value: T) -> Self {
        Self {
            saved: value.clone(),
            draft: value,
            errors: Vec::new(),
            validation: Validation::default(),
            submitting: false,
        }
    }
    pub fn value(&self) -> &T {
        &self.draft
    }
    /// Last successful save (or the constructor value before the first save).
    pub fn saved(&self) -> &T {
        &self.saved
    }
    /// Useful before navigation, closing a window or discarding a draft.
    pub fn is_dirty(&self) -> bool
    where
        T: PartialEq,
    {
        self.draft != self.saved
    }
    pub fn is_submitting(&self) -> bool {
        self.submitting
    }
    pub fn error(&self, id: &str) -> Option<&str> {
        self.errors
            .iter()
            .chain(&self.validation.errors)
            .find(|e| e.field == id)
            .map(|e| e.message.as_str())
    }
    /// Clear the edited field's stale error and keep other validation results.
    /// A pending submission owns its draft until `finish`.
    pub fn edit(&mut self, id: &str, edit: impl FnOnce(&mut T)) -> bool {
        self.edit_fields([id], edit)
    }
    /// Apply one edit and clear stale messages on the affected fields.
    /// Include dependent or removed IDs. Use stable keys, never row positions.
    /// An edit invalidates any whole-draft validation in flight.
    pub fn edit_fields(
        &mut self,
        fields: impl IntoIterator<Item = impl AsRef<str>>,
        edit: impl FnOnce(&mut T),
    ) -> bool {
        if self.submitting {
            return false;
        }
        self.validation.pending = None;
        edit(&mut self.draft);
        if self.errors.is_empty() && self.validation.errors.is_empty() {
            return true;
        }
        let mut fields = fields.into_iter();
        if fields.size_hint().1 == Some(1) {
            // Single-field typing should not allocate a batch index.
            if let Some(field) = fields.next() {
                let id = field.as_ref();
                self.errors.retain(|e| e.field != id);
                self.validation.errors.retain(|e| e.field != id);
            }
        } else {
            // A paste can change many dependent fields in one transaction.
            let ids = fields.collect::<Vec<_>>();
            let affected: std::collections::HashSet<&str> = ids.iter().map(AsRef::as_ref).collect();
            self.errors.retain(|e| !affected.contains(e.field.as_str()));
            self.validation
                .errors
                .retain(|e| !affected.contains(e.field.as_str()));
        }
        true
    }

    /// Start an optional asynchronous check of the current draft. Deliver
    /// errors in visual focus order with [`Self::resolve_validation`].
    /// A second check supersedes the first. Saving freezes the draft.
    pub fn begin_validation(&mut self) -> Option<Request> {
        (!self.submitting).then(|| Request::start(&mut self.validation.pending))
    }
    /// Whether submitting is temporarily blocked by an asynchronous check.
    pub fn is_validating(&self) -> bool {
        self.validation.pending.is_some()
    }
    /// Cancel a pending check without editing the draft or clearing existing errors.
    /// A late result will be ignored. Returns whether a request was pending.
    pub fn cancel_validation(&mut self) -> bool {
        self.validation.pending.take().is_some()
    }
    /// Accept only the latest check belonging to this unmodified draft.
    /// Return false for stale or foreign responses. An empty list clears
    /// asynchronous errors without discarding unrelated local errors.
    pub fn resolve_validation(&mut self, request: Request, errors: Vec<FieldError>) -> bool {
        if !request.matches(&self.validation.pending) {
            return false;
        }
        self.validation.pending = None;
        self.validation.errors = errors;
        true
    }
    /// The first local error, then the first asynchronous error, is the
    /// field to focus. A pending validation or duplicate submission returns
    /// `Ok(None)` and must not produce a write.
    pub fn submit(
        &mut self,
        validate: impl FnOnce(&T) -> Vec<FieldError>,
    ) -> Result<Option<&T>, &FieldError> {
        if self.submitting || self.is_validating() {
            return Ok(None);
        }
        self.errors = validate(&self.draft);
        if let Some(error) = self
            .errors
            .first()
            .or_else(|| self.validation.errors.first())
        {
            return Err(error);
        }
        self.submitting = true;
        Ok(Some(&self.draft))
    }
    pub fn finish(&mut self, result: Result<(), FieldError>) {
        if !self.submitting {
            return;
        }
        self.submitting = false;
        match result {
            Ok(()) => self.saved.clone_from(&self.draft),
            Err(error) => self.errors = vec![error],
        }
    }
    /// Restore the last committed data. Synchronize the returned value with
    /// the host's input entities before notifying the view.
    pub fn reset(&mut self) -> Option<&T> {
        if self.submitting {
            return None;
        }
        self.errors.clear();
        self.validation = Validation::default();
        self.draft.clone_from(&self.saved);
        Some(&self.draft)
    }
}

/// A response is accepted only by the instance that started this request.
/// A weak token cannot keep the host, result or task alive.
#[derive(Debug)]
pub struct Request(std::sync::Weak<()>);

impl Request {
    fn start(slot: &mut Option<Arc<()>>) -> Self {
        let token = Arc::new(());
        let request = Self(Arc::downgrade(&token));
        *slot = Some(token);
        request
    }
    fn matches(&self, slot: &Option<Arc<()>>) -> bool {
        slot.as_ref()
            .is_some_and(|live| self.0.ptr_eq(&Arc::downgrade(live)))
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.strong_count() == 0
    }
}

/// Presentation state of a resource. Empty data is a normal completed response.
#[derive(Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadState<T, E> {
    #[default]
    Idle,
    Loading,
    Empty,
    Ready(T),
    Failed(E),
}

#[derive(Debug)]
pub struct Resource<T, E = String> {
    state: LoadState<T, E>,
    pending: Option<Arc<()>>,
}

impl<T, E> Default for Resource<T, E> {
    fn default() -> Self {
        Self {
            state: LoadState::Idle,
            pending: None,
        }
    }
}

impl<T, E> Resource<T, E> {
    pub fn state(&self) -> &LoadState<T, E> {
        &self.state
    }
    /// Start a request or retry. Superseded tokens become cancelled immediately.
    pub fn begin(&mut self) -> Request {
        self.state = LoadState::Loading;
        Request::start(&mut self.pending)
    }
    pub fn cancel(&mut self) {
        if self.pending.take().is_some() {
            self.state = LoadState::Idle;
        }
    }
    /// Returns true when the owner should notify its view. A stale result is ignored.
    pub fn resolve(&mut self, request: Request, result: Result<Option<T>, E>) -> bool {
        if !request.matches(&self.pending) {
            return false;
        }
        self.publish(result);
        true
    }

    fn publish(&mut self, result: Result<Option<T>, E>) {
        self.pending = None;
        self.state = match result {
            Ok(Some(data)) => LoadState::Ready(data),
            Ok(None) => LoadState::Empty,
            Err(error) => LoadState::Failed(error),
        };
    }
    /// Build only the visible branch. Use the error branch to offer retry.
    pub fn view(
        &self,
        idle: impl FnOnce() -> AnyElement,
        loading: impl FnOnce() -> AnyElement,
        empty: impl FnOnce() -> AnyElement,
        ready: impl FnOnce(&T) -> AnyElement,
        failed: impl FnOnce(&E) -> AnyElement,
    ) -> impl IntoElement {
        match &self.state {
            LoadState::Idle => idle(),
            LoadState::Loading => loading(),
            LoadState::Empty => empty(),
            LoadState::Ready(value) => ready(value),
            LoadState::Failed(error) => failed(error),
        }
    }
}
