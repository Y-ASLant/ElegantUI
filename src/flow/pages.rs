//! Bounded pages for consumers that own their transport and row identities.

use super::{LoadState, Request, Resource};
use std::{collections::VecDeque, fmt, num::NonZeroUsize, ops::Range, sync::Arc};

/// One request for a half-open range. The query should include the filter,
/// sort order and anything else that changes the meaning of a row index.
#[derive(Debug)]
pub struct PageRequest<Q> {
    query: Q,
    range: Range<usize>,
    token: Request,
}

impl<Q> PageRequest<Q> {
    pub fn query(&self) -> &Q {
        &self.query
    }
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }
    /// A cancelled request may stop work early. The receiver also checks the token.
    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }
}

/// A transport error or a response inconsistent with its reported total.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PageError<E> {
    Source(E),
    RowCount { expected: usize, received: usize },
}

impl<E: fmt::Display> fmt::Display for PageError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => e.fmt(f),
            Self::RowCount { expected, received } => {
                write!(f, "expected {expected} page rows, received {received}")
            }
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for PageError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(e) => Some(e),
            Self::RowCount { .. } => None,
        }
    }
}

/// One active page, latest-request-wins delivery and a small, bounded LRU.
/// Network calls and authentication belong to the application. On a page
/// change, replace the displayed rows by stable ID, never by position.
///
/// ```
/// use elegant_ui::flow::PagedResource;
/// use std::num::NonZeroUsize;
/// let mut pages = PagedResource::<_, u64>::new(NonZeroUsize::new(2).unwrap(), 3);
/// let request = pages.request(("open", "name"), 3).unwrap();
/// assert_eq!(request.range(), 2..4);
/// assert!(pages.resolve(request, Ok((3, vec![41]))));
/// assert_eq!(pages.rows(), &[41]);
/// assert!(pages.request(("open", "name"), 2).is_none()); // cached
/// ```
#[derive(Debug)]
pub struct PagedResource<Q, T, E = String> {
    page_size: NonZeroUsize,
    capacity: usize,
    query: Option<Q>,
    start: usize,
    total: Option<usize>,
    pages: VecDeque<(usize, Arc<[T]>)>,
    current: Resource<Arc<[T]>, PageError<E>>,
}

impl<Q: Clone + PartialEq, T, E> PagedResource<Q, T, E> {
    /// A capacity of zero keeps only the displayed result and disables caching.
    pub fn new(page_size: NonZeroUsize, capacity: usize) -> Self {
        Self {
            page_size,
            capacity,
            query: None,
            start: 0,
            total: None,
            pages: VecDeque::new(),
            current: Resource::default(),
        }
    }

    pub fn state(&self) -> &LoadState<Arc<[T]>, PageError<E>> {
        self.current.state()
    }
    pub fn rows(&self) -> &[T] {
        match self.state() {
            LoadState::Ready(rows) => rows,
            _ => &[],
        }
    }
    /// Index of the first row in the requested page.
    pub fn start(&self) -> usize {
        self.start
    }
    /// Total for the active query, if a response has established it.
    pub fn total(&self) -> Option<usize> {
        self.total
    }
    pub fn cached_pages(&self) -> usize {
        self.pages.len()
    }

    /// Select the page containing `row`. On a cache hit or duplicate pending
    /// request, return None. Inspect [`Self::state`] to distinguish the two.
    pub fn request(&mut self, query: Q, row: usize) -> Option<PageRequest<Q>> {
        let size = self.page_size.get();
        let start = row - row % size;
        if self.query.as_ref() != Some(&query) {
            self.invalidate();
            self.query = Some(query);
        } else if self.start == start && matches!(self.state(), LoadState::Loading) {
            return None;
        }
        self.start = start;
        if let Some(ix) = self.pages.iter().position(|(first, _)| *first == start)
            && let Some(page) = self.pages.remove(ix)
        {
            self.current.publish(Ok(Some(page.1.clone())));
            self.pages.push_back(page);
            return None;
        }
        self.fetch()
    }

    /// Fetch the last requested page again, bypassing its cached value.
    pub fn retry(&mut self) -> Option<PageRequest<Q>> {
        self.pages.retain(|(start, _)| *start != self.start);
        self.fetch()
    }

    fn fetch(&mut self) -> Option<PageRequest<Q>> {
        let query = self.query.clone()?;
        Some(PageRequest {
            query,
            range: self.start..self.start.saturating_add(self.page_size.get()),
            token: self.current.begin(),
        })
    }

    /// Publish a complete page and the total number of filtered rows.
    /// Errors, including truncated pages, are retryable. A late response
    /// cannot modify the cache, total or current error.
    pub fn resolve(&mut self, request: PageRequest<Q>, result: Result<(usize, Vec<T>), E>) -> bool {
        if !request.token.matches(&self.current.pending) {
            return false;
        }
        let result = result.map_err(PageError::Source).and_then(|(total, rows)| {
            let expected = total.min(request.range.end).saturating_sub(self.start);
            if rows.len() != expected {
                return Err(PageError::RowCount {
                    expected,
                    received: rows.len(),
                });
            }
            if self.total.replace(total) != Some(total) {
                self.pages.clear();
            }
            if rows.is_empty() {
                return Ok(None);
            }
            let rows: Arc<[T]> = rows.into();
            if self.capacity > 0 {
                if self.pages.len() >= self.capacity {
                    self.pages.pop_front();
                }
                self.pages.push_back((self.start, rows.clone()));
            }
            Ok(Some(rows))
        });
        self.current.publish(result);
        true
    }

    /// Stop a pending fetch, retaining the cache for this query.
    pub fn cancel(&mut self) {
        self.current.cancel();
    }

    /// Drop all cached pages and cancel pending work after a mutation.
    /// [`Self::retry`] will still use the last query and range.
    pub fn invalidate(&mut self) {
        self.pages.clear();
        self.current = Resource::default();
        self.total = None;
    }
}
