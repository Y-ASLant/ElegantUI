//! Host-owned editing and asynchronous data. No global task lists or I/O.
use crate::kit::{AnyElement, IntoElement};
use std::sync::Arc;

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
    submitting: bool,
}

impl<T: Clone> FormModel<T> {
    pub fn new(value: T) -> Self {
        Self {
            saved: value.clone(),
            draft: value,
            errors: Vec::new(),
            submitting: false,
        }
    }
    pub fn value(&self) -> &T {
        &self.draft
    }
    pub fn is_submitting(&self) -> bool {
        self.submitting
    }
    pub fn error(&self, id: &str) -> Option<&str> {
        self.errors
            .iter()
            .find(|e| e.field == id)
            .map(|e| e.message.as_str())
    }
    /// Clear the edited field's stale error and keep other validation results.
    /// A pending submission owns its draft until `finish`.
    pub fn edit(&mut self, id: &str, edit: impl FnOnce(&mut T)) -> bool {
        if self.submitting {
            return false;
        }
        edit(&mut self.draft);
        self.errors.retain(|e| e.field != id);
        true
    }
    /// The first error is the field to focus. An in-flight duplicate returns
    /// `Ok(None)` and must not produce another write.
    pub fn submit(
        &mut self,
        validate: impl FnOnce(&T) -> Vec<FieldError>,
    ) -> Result<Option<&T>, &FieldError> {
        if self.submitting {
            return Ok(None);
        }
        self.errors = validate(&self.draft);
        if let Some(error) = self.errors.first() {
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
        self.draft.clone_from(&self.saved);
        Some(&self.draft)
    }
}

/// A response is accepted only by the instance that started this request.
/// A weak token cannot keep the host, result or task alive.
#[derive(Debug)]
pub struct Request(std::sync::Weak<()>);

impl Request {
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
        let token = Arc::new(());
        let request = Request(Arc::downgrade(&token));
        self.pending = Some(token);
        self.state = LoadState::Loading;
        request
    }
    pub fn cancel(&mut self) {
        if self.pending.take().is_some() {
            self.state = LoadState::Idle;
        }
    }
    /// Returns true when the owner should notify its view. A stale result is ignored.
    pub fn resolve(&mut self, request: Request, result: Result<Option<T>, E>) -> bool {
        if !self
            .pending
            .as_ref()
            .is_some_and(|live| std::sync::Weak::ptr_eq(&request.0, &Arc::downgrade(live)))
        {
            return false;
        }
        self.pending = None;
        self.state = match result {
            Ok(Some(data)) => LoadState::Ready(data),
            Ok(None) => LoadState::Empty,
            Err(error) => LoadState::Failed(error),
        };
        true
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
