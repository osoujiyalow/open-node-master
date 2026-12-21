//! Retry policy and explicit cleanup for fallible operations. No device access.
use crate::Diagnostic;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Only a repeatable read with no external write in the callback.
    Read,
    /// Includes queries that transmit a command before receiving a reply.
    Write,
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct Recovery<T> {
    pub result: Result<T, Diagnostic>,
    /// Excludes the first call. Compute total attempts in u64.
    pub retries: u32,
}

/// Only retry explicitly classified read failures. Never call the classifier
/// for writes. A changed failure on a later attempt must qualify independently.
pub fn retry<T>(
    operation: Operation,
    limit: u32,
    mut run: impl FnMut() -> Result<T, Diagnostic>,
    mut retryable: impl FnMut(&Diagnostic) -> bool,
) -> Recovery<T> {
    let mut retries = 0;
    loop {
        let result = run();
        if operation == Operation::Read
            && retries < limit
            && result.as_ref().is_err_and(&mut retryable)
        {
            retries += 1;
        } else {
            return Recovery { result, retries };
        }
    }
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub struct Cleanup<T> {
    /// Every acquired item paired with its own outcome, in release order.
    pub releases: Vec<(T, Result<(), Diagnostic>)>,
    pub primary: Option<Diagnostic>,
    pub related: Vec<Diagnostic>,
}

/// Consume the acquisition list in reverse order, attempting each release
/// once. A pre-existing failure takes precedence over any release failure.
/// If a callback unwinds, record a worker failure beside that resource and
/// continue. Release callbacks must be independent of earlier release outcomes.
pub fn cleanup<T>(
    mut primary: Option<Diagnostic>,
    acquired: Vec<T>,
    mut release: impl FnMut(&T) -> Result<(), Diagnostic>,
) -> Cleanup<T> {
    let mut releases = Vec::with_capacity(acquired.len());
    let mut related = Vec::new();
    for item in acquired.into_iter().rev() {
        let outcome = catch_unwind(AssertUnwindSafe(|| release(&item)))
            .unwrap_or_else(|_| Err(Diagnostic::new("WORKER", "cleanup")));
        if let Err(error) = &outcome {
            if primary.is_none() {
                primary = Some(error.clone());
            } else {
                related.push(error.clone());
            }
        }
        releases.push((item, outcome));
    }
    Cleanup {
        releases,
        primary,
        related,
    }
}

#[cfg(test)]
mod tests {
    use super::{Operation::*, *};

    fn failure(node: &str) -> Diagnostic {
        Diagnostic::new("IO", node)
    }

    #[test]
    fn retry_limit_excludes_initial_attempt() {
        for limit in [0, 2] {
            let mut calls = 0;
            let report = retry::<()>(
                Read,
                limit,
                || {
                    calls += 1;
                    Err(failure("read"))
                },
                |_| true,
            );
            assert_eq!(report.result, Err(failure("read")));
            assert_eq!(report.retries, limit);
            assert_eq!(calls, limit + 1);
        }
    }

    #[test]
    fn read_stops_on_success_or_permanent_failure() {
        for last in [Ok(42), Err(Diagnostic::new("UTF8", "frame"))] {
            let mut replies = [Err(failure("read")), last.clone()].into_iter();
            let report = retry(
                Read,
                u32::MAX,
                || replies.next().unwrap(),
                |error| error.code == "IO",
            );
            assert_eq!(report.result, last);
            assert_eq!(report.retries, 1);
        }
        let report = retry::<()>(Read, 2, || Err(failure("read")), |_| false);
        assert_eq!(report.retries, 0);
    }

    #[test]
    fn ambiguous_write_is_never_replayed() {
        let mut sent = 0;
        let report = retry::<()>(
            Write,
            2,
            || {
                sent += 1;
                Err(failure("ack"))
            },
            |_| panic!("write classification should be skipped"),
        );
        assert_eq!(sent, 1);
        assert_eq!(report.retries, 0);
        assert_eq!(report.result, Err(failure("ack")));
    }

    #[test]
    fn cleanup_keeps_primary_and_all_other_failures_in_release_order() {
        let mut calls = Vec::new();
        let report = cleanup(
            Some(failure("timeout")),
            vec!["機器", "入出力", "task"],
            |&key| {
                calls.push(key);
                if key == "入出力" {
                    Ok(())
                } else {
                    Err(failure(key))
                }
            },
        );
        assert_eq!(calls, ["task", "入出力", "機器"]);
        assert_eq!(report.primary, Some(failure("timeout")));
        assert_eq!(report.related, [failure("task"), failure("機器")]);
        assert_eq!(
            report.releases,
            [
                ("task", Err(failure("task"))),
                ("入出力", Ok(())),
                ("機器", Err(failure("機器")))
            ]
        );
    }

    #[test]
    fn first_release_failure_becomes_primary_and_unwind_does_not_skip_remaining_items() {
        let report = cleanup(None, vec![1, 2, 3], |&id| match id {
            3 => Err(failure("task")),
            2 => panic!("cleanup"),
            _ => Ok(()),
        });
        assert_eq!(report.primary, Some(failure("task")));
        assert_eq!(report.related, [Diagnostic::new("WORKER", "cleanup")]);
        assert_eq!(report.releases.last(), Some(&(1, Ok(()))));
        let empty = cleanup(None, Vec::<()>::new(), |_| unreachable!());
        assert!(empty.primary.is_none() && empty.related.is_empty() && empty.releases.is_empty());
    }
}
