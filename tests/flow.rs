//! Host-owned validation and paged data through the published API.
use elegant_ui::flow::{FieldError, FormModel, LoadState, PageError, PagedResource};
use std::num::NonZeroUsize;

#[test]
fn linked_fields_keep_their_errors_by_key_after_reordering() {
    let mut form = FormModel::new(vec![("A", 12, 4), ("B", 6, 2)]);
    assert!(!form.is_dirty());
    form.edit_fields(["A/stock", "A/reserved"], |rows| rows[0].1 = 2);
    let check = form.begin_validation().unwrap();
    assert!(form.is_validating());
    assert!(form.submit(|_| panic!("still checking")).unwrap().is_none());
    assert!(form.resolve_validation(
        check,
        vec![
            FieldError::new("A/reserved", "Over limit"),
            FieldError::new("B/stock", "Stale count"),
        ]
    ));
    form.edit("order", |rows| rows.reverse());
    assert_eq!(form.error("A/reserved"), Some("Over limit"));
    assert_eq!(form.submit(|_| vec![]).unwrap_err().field, "A/reserved");
    form.edit_fields(["A/stock", "A/reserved"], |rows| rows[1].1 = 5);
    assert_eq!(form.error("A/reserved"), None);
    assert_eq!(form.error("B/stock"), Some("Stale count"));
    form.edit_fields(["B/stock", "B/reserved"], |rows| {
        rows.remove(0);
    });
    assert!(form.is_dirty());
    assert_eq!(form.submit(|_| vec![]).unwrap().unwrap(), &[("A", 5, 4)]);
    assert!(form.begin_validation().is_none());
    assert!(!form.edit("A/stock", |rows| rows.clear()));
    assert!(form.submit(|_| vec![]).unwrap().is_none());
    form.finish(Err(FieldError::new("A/stock", "Conflict")));
    assert!(form.is_dirty());
    assert_eq!(form.saved()[0], ("A", 12, 4));
    assert_eq!(form.error("A/stock"), Some("Conflict"));
    form.submit(|_| vec![]).unwrap();
    form.finish(Ok(()));
    assert!(!form.is_dirty());
    assert_eq!(form.saved(), &[("A", 5, 4)]);
}

#[test]
fn a_large_paste_clears_only_affected_errors_from_both_sources() {
    let mut form = FormModel::new(0);
    let checks = form.begin_validation().unwrap();
    let errors = |offset| {
        (0..2048)
            .map(|i| FieldError::new(format!("{}", i * 2 + offset), "bad"))
            .collect::<Vec<_>>()
    };
    assert!(form.resolve_validation(checks, errors(1)));
    assert!(form.submit(|_| errors(0)).is_err());
    assert!(
        form.edit_fields((0..4094).map(|n| n.to_string()).chain(["1".into()]), |n| {
            *n += 1
        })
    );
    assert_eq!(*form.value(), 1);
    assert_eq!(form.error("0"), None);
    assert_eq!(form.error("4093"), None);
    assert_eq!(form.error("4094"), Some("bad"));
    assert_eq!(form.error("4095"), Some("bad"));
    assert!(form.edit("4094", |n| *n += 1));
    assert_eq!(form.error("4094"), None);
    assert_eq!(form.error("4095"), Some("bad"));
}

#[test]
fn validation_cannot_outlive_an_edit_reset_retry_or_its_owner() {
    let mut form = FormModel::new(0);
    let old = form.begin_validation().unwrap();
    let current = form.begin_validation().unwrap();
    assert!(old.is_cancelled());
    assert!(!form.resolve_validation(old, vec![FieldError::new("sku", "late")]));
    let mut copy = form.clone();
    assert!(!copy.is_validating());
    assert!(!copy.resolve_validation(current, vec![]));
    assert!(form.is_validating());
    let edit = form.begin_validation().unwrap();
    form.edit("sku", |v| *v = 1);
    assert!(edit.is_cancelled());
    assert!(!form.resolve_validation(edit, vec![]));
    let reset = form.begin_validation().unwrap();
    assert_eq!(form.reset(), Some(&0));
    assert!(reset.is_cancelled());
    assert!(!form.resolve_validation(reset, vec![]));
    let stopped = form.begin_validation().unwrap();
    assert!(form.cancel_validation());
    assert!(!form.cancel_validation());
    assert!(stopped.is_cancelled());
    let closing = form.begin_validation().unwrap();
    let _copy = form.clone();
    drop(form);
    assert!(closing.is_cancelled());
}

#[test]
fn async_errors_do_not_hide_local_errors_or_survive_a_successful_retry() {
    let mut form = FormModel::new(String::new());
    let check = form.begin_validation().unwrap();
    assert!(form.resolve_validation(check, vec![FieldError::new("server", "Unavailable")]));
    let local = |_: &String| vec![FieldError::new("name", "Required")];
    assert_eq!(form.submit(local).unwrap_err().field, "name");
    assert_eq!(form.error("server"), Some("Unavailable"));
    let retry = form.begin_validation().unwrap();
    assert!(form.resolve_validation(retry, vec![]));
    assert_eq!(form.error("name"), Some("Required"));
    assert_eq!(form.error("server"), None);
}

type Pages = PagedResource<(&'static str, bool), u64, &'static str>;

fn pages(capacity: usize) -> Pages {
    Pages::new(NonZeroUsize::new(2).unwrap(), capacity)
}

#[test]
fn stale_and_foreign_responses_cannot_repopulate_a_cleared_page() {
    let mut rows = pages(2);
    let mut other = pages(1);
    let old = rows.request(("all", false), 1).unwrap();
    assert_eq!(old.range(), 0..2);
    assert!(rows.request(("all", false), 0).is_none());
    let ordered = rows.request(("all", true), 1).unwrap();
    let next = rows.request(("live", true), 3).unwrap();
    assert!(old.is_cancelled() && ordered.is_cancelled());
    assert_eq!(next.query(), &("live", true));
    assert_eq!(next.range(), 2..4);
    let alien = other.request(("live", true), 3).unwrap();
    assert!(!rows.resolve(alien, Ok((4, vec![10, 11]))));
    assert_eq!(rows.total(), None);
    assert!(rows.resolve(next, Ok((3, vec![91]))));
    assert!(!rows.resolve(old, Ok((2, vec![1, 2]))));
    assert!(!rows.resolve(ordered, Err("late")));
    assert_eq!(rows.rows(), [91]);
    assert_eq!(
        (rows.start(), rows.total(), rows.cached_pages()),
        (2, Some(3), 1)
    );
}

#[test]
fn a_cache_hit_cancels_pending_work_and_promotes_only_that_page() {
    let mut rows = pages(2);
    let q = ("active", false);
    for row in [0, 2] {
        let r = rows.request(q, row).unwrap();
        rows.resolve(r, Ok((6, vec![row as u64, row as u64 + 1])));
    }
    let abandoned = rows.request(q, 4).unwrap();
    assert!(rows.request(q, 1).is_none());
    assert!(abandoned.is_cancelled());
    assert!(!rows.resolve(abandoned, Ok((6, vec![4, 5]))));
    assert_eq!(rows.rows(), [0, 1]);
    let third = rows.request(q, 4).unwrap();
    rows.resolve(third, Ok((6, vec![4, 5])));
    assert_eq!(rows.cached_pages(), 2);
    assert!(rows.request(q, 0).is_none());
    assert!(rows.request(q, 2).is_some());
    let fresh = rows.retry().unwrap();
    rows.resolve(fresh, Ok((3, vec![2])));
    assert_eq!(
        rows.cached_pages(),
        1,
        "a new total invalidates other pages"
    );
    rows.invalidate();
    assert_eq!(rows.total(), None);
    assert!(rows.rows().is_empty());
    assert_eq!(rows.retry().unwrap().range(), 2..4);
}

#[test]
fn bad_pages_retry_without_publishing_partial_data() {
    let mut rows = pages(0);
    assert!(rows.retry().is_none());
    let q = ("active", true);
    let request = rows.request(q, 0).unwrap();
    rows.resolve(request, Err("offline"));
    assert_eq!(
        rows.state(),
        &LoadState::Failed(PageError::Source("offline"))
    );
    for count in [0, 1, 3] {
        let request = rows.retry().unwrap();
        assert!(rows.resolve(request, Ok((3, vec![1; count]))));
        assert_eq!(
            rows.state(),
            &LoadState::Failed(PageError::RowCount {
                expected: 2,
                received: count
            })
        );
        assert_eq!(rows.total(), None);
    }
    let request = rows.retry().unwrap();
    rows.resolve(request, Ok((2, vec![21, 22])));
    assert_eq!(rows.rows(), [21, 22]);
    assert_eq!(rows.cached_pages(), 0);
    let loading = rows.request(q, 0).unwrap();
    rows.cancel();
    assert!(loading.is_cancelled());
    assert_eq!(rows.state(), &LoadState::Idle);
    let past_end = rows.request(q, usize::MAX).unwrap();
    assert_eq!(past_end.range().end, usize::MAX);
    rows.resolve(past_end, Ok((0, vec![])));
    assert_eq!(rows.state(), &LoadState::Empty);
    assert_eq!(rows.total(), Some(0));
}
