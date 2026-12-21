//! IMG-005/006. Frame numbers originate at capture. Only observations from
//! the same acquisition session should be compared.
use serde::Serialize;

/// Return only the original capture number. External images may have no
/// sequence metadata. Zero is a valid number, not a missing-value sentinel.
pub trait FrameNumber {
    fn frame_number(&self) -> Option<u64>;
}

/// An image payload and the optional number provided by its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame<T> {
    pub image: T,
    pub number: Option<u64>,
}

impl<T> FrameNumber for Frame<T> {
    fn frame_number(&self) -> Option<u64> {
        self.number
    }
}

impl FrameNumber for crate::synchronized::Commit {
    fn frame_number(&self) -> Option<u64> {
        Some(self.number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceStatus {
    First,
    Consecutive,
    Gap,
    Duplicate,
    OutOfOrder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SequenceReport {
    pub missing: u64,
    pub status: SequenceStatus,
}

/// Compare two recorded sequence numbers. A decreasing value is not a wrap.
pub fn compare(previous: u64, current: u64) -> SequenceReport {
    let (status, missing) = match current.checked_sub(previous) {
        None => (SequenceStatus::OutOfOrder, 0),
        Some(0) => (SequenceStatus::Duplicate, 0),
        Some(1) => (SequenceStatus::Consecutive, 0),
        Some(delta) => (SequenceStatus::Gap, delta - 1),
    };
    SequenceReport { missing, status }
}

/// One tracker per camera stream. Reset at the start of every acquisition.
#[derive(Debug, Default)]
pub struct SequenceTracker {
    previous: Option<u64>,
}

impl SequenceTracker {
    /// Compare adjacent observations in arrival order, even after reordering.
    pub fn observe(&mut self, current: u64) -> SequenceReport {
        match self.previous.replace(current) {
            Some(previous) => compare(previous, current),
            None => SequenceReport {
                missing: 0,
                status: SequenceStatus::First,
            },
        }
    }

    pub fn reset(&mut self) {
        self.previous = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SequenceStatus::*;

    fn report(status: SequenceStatus, missing: u64) -> SequenceReport {
        SequenceReport { status, missing }
    }

    #[test]
    fn reading_metadata_never_acquires_another_frame() {
        let mut captures = 0;
        let mut capture = || {
            captures += 1;
            Frame {
                image: [1, 2, 3],
                number: Some(0),
            }
        };
        let frame = capture();
        let before = captures;
        assert_eq!(frame.frame_number(), Some(0));
        assert_eq!(frame.frame_number(), Some(0));
        assert_eq!(captures, before);
        let external = Frame {
            image: frame.image,
            number: None,
        };
        assert_eq!(external.frame_number(), None);
    }

    #[test]
    fn distinguish_gaps_duplicates_and_out_of_order_arrival() {
        let mut stream = SequenceTracker::default();
        assert_eq!(stream.observe(7), report(First, 0));
        assert_eq!(stream.observe(10), report(Gap, 2));
        assert_eq!(stream.observe(10), report(Duplicate, 0));
        assert_eq!(stream.observe(8), report(OutOfOrder, 0));
        assert_eq!(stream.observe(9), report(Consecutive, 0));
    }

    #[test]
    fn restart_and_other_streams_have_independent_baselines() {
        let mut a = SequenceTracker::default();
        let mut b = SequenceTracker::default();
        assert_eq!(a.observe(99), report(First, 0));
        assert_eq!(b.observe(0), report(First, 0));
        a.reset();
        assert_eq!(a.observe(0), report(First, 0));
        assert_eq!(b.observe(3), report(Gap, 2));
        assert_eq!(a.observe(1), report(Consecutive, 0));
    }

    #[test]
    fn u64_boundaries_use_integer_differences_and_never_wrap() {
        assert_eq!(compare(0, u64::MAX), report(Gap, u64::MAX - 1));
        assert_eq!(compare(u64::MAX, 0), report(OutOfOrder, 0));
        assert_eq!(compare(u64::MAX, u64::MAX), report(Duplicate, 0));
        assert_eq!(compare(u64::MAX - 1, u64::MAX), report(Consecutive, 0));
        assert_eq!(compare(1 << 53, (1 << 53) + 3), report(Gap, 2));
    }
}
