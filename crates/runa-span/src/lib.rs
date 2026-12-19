//! Byte-offset source spans.
//!
//! This crate provides [`Span`], a half-open range of `u32` offsets that
//! identifies a location in a source text, for example to report an error.
//! A span converts to a [`Range`] to index the original
//! input. It is a small stand-in for `rustc_span::Span`, without the global
//! source map.

#![no_std]

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

use core::error::Error;
use core::fmt;
use core::ops::Range;

/// A half-open byte range `[start, end)` into a source text.
///
/// A `Span` is two `u32` offsets and occupies 8 bytes. Sources larger than
/// `u32::MAX` bytes are not representable; use [`Span::try_from_usize`] to
/// detect that case at the boundary where offsets are produced.
///
/// The invariant `start <= end` is checked by [`Span::new`]. The fields are
/// private so that the invariant cannot be bypassed by struct literal syntax.
///
/// # Examples
///
/// ```
/// use runa_span::Span;
///
/// let source = "Hello, world!";
/// let hello = Span::new(0, 5);
/// let world = Span::new(7, 13);
/// let full = hello.to(world);
///
/// assert_eq!(&source[hello.range_usize()], "Hello");
/// assert_eq!(&source[world.range_usize()], "world!");
/// assert_eq!(&source[full.range_usize()], "Hello, world!");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    // The offset of the first byte of the span, inclusive.
    start: u32,

    // The offset one past the last byte of the span, exclusive.
    end: u32,
}

impl Span {
    /// A placeholder for nodes that have no location in the source.
    ///
    /// This is indistinguishable from an empty span at offset zero, so it
    /// must not be used to represent a real position.
    pub const DUMMY: Self = Self { start: 0, end: 0 };

    /// Creates a span covering `[start, end)`.
    ///
    /// # Panics
    ///
    /// Panics if `start > end`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn new(start: u32, end: u32) -> Self {
        assert!(start <= end, "span start cannot be greater than end");
        Self { start, end }
    }

    /// Creates a span from `usize` byte offsets.
    ///
    /// Unlike [`Span::try_from_usize`], this does not report a bad input. It
    /// is for callers that have already established the bounds, for instance
    /// by rejecting a source longer than [`u32::MAX`] bytes up front. Use
    /// [`Span::try_from_usize`] for offsets that are not known to be valid.
    ///
    /// Panics in debug builds if the bounds are violated. In release builds an
    /// offset past [`u32::MAX`] saturates, and a `start` past `end` is clamped
    /// to `end`, so the result is always a valid span.
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// assert_eq!(Span::from_usize(2, 7), Span::new(2, 7));
    /// ```
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn from_usize(start: usize, end: usize) -> Self {
        debug_assert!(start <= end, "span start cannot be greater than end");
        debug_assert!(end <= u32::MAX as usize, "span end exceeds u32::MAX");

        let end = saturate(end);
        let start = min(saturate(start), end);
        Self { start, end }
    }

    /// Creates a span from `usize` byte offsets.
    ///
    /// Returns `None` if `start > end` or if `end` exceeds [`u32::MAX`].
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// assert_eq!(Span::try_from_usize(2, 7), Some(Span::new(2, 7)));
    /// assert_eq!(Span::try_from_usize(7, 2), None);
    /// ```
    #[inline]
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "`end` is checked against `u32::MAX`, and `start <= end`"
    )]
    pub const fn try_from_usize(start: usize, end: usize) -> Option<Self> {
        if start > end || end > u32::MAX as usize {
            return None;
        }
        Some(Self { start: start as u32, end: end as u32 })
    }

    /// Creates an empty span at `offset`.
    ///
    /// The bounds are the same as for [`Span::from_usize`].
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn at(offset: usize) -> Self {
        Self::from_usize(offset, offset)
    }

    /// Creates a span from a [`Range<u32>`].
    ///
    /// # Panics
    ///
    /// Panics if `range.start > range.end`. Use [`TryFrom`] for a range that is
    /// not known to be well formed.
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn from_range(range: Range<u32>) -> Self {
        Self::new(range.start, range.end)
    }

    /// Returns the span with its end moved to `end`, keeping its start.
    ///
    /// The bounds are the same as for [`Span::new`].
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn with_end(self, end: u32) -> Self {
        Self::new(self.start(), end)
    }

    /// Returns the span with its end moved to `end`, keeping its start.
    ///
    /// The bounds are the same as for [`Span::from_usize`].
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn with_end_usize(self, end: usize) -> Self {
        Self::from_usize(self.start_usize(), end)
    }

    /// Returns the offset of the first byte, inclusive.
    #[inline]
    #[must_use]
    pub const fn start(self) -> u32 {
        self.start
    }

    /// Returns the offset of the first byte, inclusive, as an index.
    #[inline]
    #[must_use]
    pub const fn start_usize(self) -> usize {
        self.start as usize
    }

    /// Returns the offset one past the last byte, exclusive.
    #[inline]
    #[must_use]
    pub const fn end(self) -> u32 {
        self.end
    }

    /// Returns the offset one past the last byte, exclusive, as an index.
    #[inline]
    #[must_use]
    pub const fn end_usize(self) -> usize {
        self.end as usize
    }

    /// Returns the length of the span in bytes.
    #[inline]
    #[must_use]
    pub const fn len(self) -> usize {
        self.end_usize() - self.start_usize()
    }

    /// Returns `true` if the span covers no bytes.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Returns the span from the start of `self` to the end of `other`.
    ///
    /// # Panics
    ///
    /// Panics if `self.start > other.end`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub const fn to(self, other: Self) -> Self {
        Self::new(self.start, other.end)
    }

    /// Returns the smallest span that covers both `self` and `other`.
    ///
    /// Unlike [`Span::to`], the operands may be given in any order.
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// let a = Span::new(10, 15);
    /// let b = Span::new(2, 6);
    /// assert_eq!(a.join(b), Span::new(2, 15));
    /// ```
    #[inline]
    #[must_use]
    pub const fn join(self, other: Self) -> Self {
        Self { start: min(self.start, other.start), end: max(self.end, other.end) }
    }

    /// Returns `true` if `other` lies entirely within `self`.
    ///
    /// Both bounds are inclusive, so every span contains itself, and contains
    /// any empty span located at one of its offsets, the two ends included.
    ///
    /// ```text
    /// self:  [=========]  1..10
    /// other:   [=====]    3..8   -> true
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// assert!(Span::new(1, 10).contains(Span::new(3, 8)));
    /// assert!(!Span::new(3, 8).contains(Span::new(1, 10)));
    /// ```
    #[inline]
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    /// Returns `true` if `self` and `other` share at least one byte.
    ///
    /// An empty span shares no bytes with anything, but it is reported as
    /// intersecting a span that strictly encloses its offset. An empty span
    /// at either end of the other span does not intersect it.
    ///
    /// ```text
    /// self:  [=======]      1..8
    /// other:     [=======]  5..12  -> true
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// assert!(Span::new(1, 8).intersects(Span::new(5, 12)));
    /// assert!(!Span::new(1, 5).intersects(Span::new(5, 12)));
    /// ```
    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Returns `true` if one span ends exactly where the other begins.
    ///
    /// ```text
    /// self:  [====]         1..5
    /// other:      [=====]   5..10  -> true
    /// ```
    ///
    /// # Examples
    ///
    /// ```
    /// use runa_span::Span;
    ///
    /// assert!(Span::new(1, 5).touches(Span::new(5, 10)));
    /// assert!(!Span::new(1, 5).touches(Span::new(6, 10)));
    /// ```
    #[inline]
    #[must_use]
    pub const fn touches(self, other: Self) -> bool {
        self.end == other.start || other.end == self.start
    }

    /// Returns the span as a [`Range<u32>`].
    #[inline]
    #[must_use]
    pub const fn range(self) -> Range<u32> {
        self.start..self.end
    }

    /// Returns the span as a [`Range<usize>`] suitable for slice indexing.
    #[inline]
    #[must_use]
    pub const fn range_usize(self) -> Range<usize> {
        self.start_usize()..self.end_usize()
    }
}

impl Default for Span {
    /// Returns [`Span::DUMMY`].
    #[inline]
    fn default() -> Self {
        Self::DUMMY
    }
}

/// Converts an offset to `u32`, saturating at [`u32::MAX`].
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the offset is compared against `u32::MAX` first"
)]
const fn saturate(offset: usize) -> u32 {
    if offset > u32::MAX as usize { u32::MAX } else { offset as u32 }
}

#[inline]
const fn min(a: u32, b: u32) -> u32 {
    if a < b { a } else { b }
}

#[inline]
const fn max(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

/// The error returned when a [`Range`] cannot be converted to a [`Span`].
///
/// This happens if the range is inverted or its end exceeds `u32::MAX`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TryFromRangeError(());

impl Error for TryFromRangeError {}

impl fmt::Display for TryFromRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("range is inverted or its end exceeds u32::MAX")
    }
}

impl TryFrom<Range<u32>> for Span {
    type Error = TryFromRangeError;

    #[inline]
    fn try_from(range: Range<u32>) -> Result<Self, Self::Error> {
        if range.start > range.end {
            return Err(TryFromRangeError(()));
        }
        Ok(Self { start: range.start, end: range.end })
    }
}

impl TryFrom<Range<usize>> for Span {
    type Error = TryFromRangeError;

    #[inline]
    fn try_from(range: Range<usize>) -> Result<Self, Self::Error> {
        Self::try_from_usize(range.start, range.end).ok_or(TryFromRangeError(()))
    }
}

impl From<Span> for Range<u32> {
    #[inline]
    fn from(span: Span) -> Self {
        span.range()
    }
}

impl From<Span> for Range<usize> {
    #[inline]
    fn from(span: Span) -> Self {
        span.range_usize()
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::string::ToString;

    const _: () = {
        let a = Span::new(2, 6);
        let b = Span::from_usize(4, 10);
        let Some(d) = Span::try_from_usize(2, 6) else { unreachable!() };
        let empty = Span::at(3);
        let from_rng = Span::from_range(2..6);

        let w1 = a.with_end(8);
        let w2 = a.with_end_usize(8);

        assert!(a.start() == 2);
        assert!(a.start_usize() == 2);
        assert!(a.end() == 6);
        assert!(a.end_usize() == 6);
        assert!(a.len() == 4);
        assert!(!a.is_empty());
        assert!(empty.is_empty());
        assert!(Span::DUMMY.is_empty());

        let joined = a.join(b);
        let spanned = a.to(b);
        assert!(joined.start() == 2 && joined.end() == 10);
        assert!(spanned.start() == 2 && spanned.end() == 10);
        assert!(joined.contains(a));
        assert!(a.intersects(b));
        assert!(empty.touches(Span::new(3, 5)));

        let r32 = from_rng.range();
        let rusize = b.range_usize();
        assert!(r32.start == 2 && r32.end == 6);
        assert!(rusize.start == 4 && rusize.end == 10);
        assert!(d.len() == 4 && w1.end() == 8 && w2.end() == 8);
    };

    #[test]
    fn memory_layout() {
        assert_eq!(size_of::<Span>(), 8);
        assert_eq!(align_of::<Span>(), 4);
    }

    #[test]
    fn accessors() {
        let span = Span::new(2, 10);

        assert_eq!(span.start(), 2);
        assert_eq!(span.end(), 10);
        assert_eq!(span.len(), 8);
        assert!(!span.is_empty());
        assert_eq!(span.range(), 2..10);
        assert_eq!(span.range_usize(), 2usize..10usize);
    }

    #[test]
    fn dummy_is_empty_at_zero() {
        assert_eq!(Span::DUMMY, Span::new(0, 0));
        assert_eq!(Span::default(), Span::DUMMY);
        assert!(Span::DUMMY.is_empty());
        assert_eq!(Span::DUMMY.len(), 0);
    }

    #[test]
    fn from_usize_builds_the_same_span_as_new() {
        assert_eq!(Span::from_usize(2, 10), Span::new(2, 10));
        assert_eq!(Span::at(4), Span::new(4, 4));
    }

    #[test]
    #[cfg(all(target_pointer_width = "64", not(debug_assertions)))]
    fn from_usize_saturates_in_release() {
        let over = u32::MAX as usize + 1;

        assert_eq!(Span::from_usize(0, over), Span::new(0, u32::MAX));
        assert_eq!(Span::from_usize(over, over), Span::new(u32::MAX, u32::MAX));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "span start cannot be greater than end")]
    fn from_usize_panics_on_an_inverted_range_in_debug() {
        let _ = Span::from_usize(10, 5);
    }

    #[test]
    fn try_from_usize_accepts_valid_range() {
        assert_eq!(Span::try_from_usize(2, 10), Some(Span::new(2, 10)));
        assert_eq!(Span::try_from_usize(4, 4), Some(Span::new(4, 4)));
    }

    #[test]
    fn try_from_usize_rejects_inverted_range() {
        assert_eq!(Span::try_from_usize(10, 2), None);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn try_from_usize_rejects_overflow() {
        let over = u32::MAX as usize + 1;

        assert_eq!(Span::try_from_usize(0, over), None);
        assert_eq!(Span::try_from_usize(0, u32::MAX as usize), Some(Span::new(0, u32::MAX)));
    }

    #[test]
    fn range_conversions() {
        let span = Span::new(4, 12);

        assert_eq!(Span::from_range(4u32..12u32), span);
        assert_eq!(Span::try_from(4u32..12u32), Ok(span));
        assert_eq!(Span::try_from(4usize..12usize), Ok(span));
        assert_eq!(Range::from(span), 4u32..12u32);
        assert_eq!(Range::from(span), 4usize..12usize);
    }

    #[test]
    #[expect(clippy::reversed_empty_ranges, reason = "the test needs an inverted range")]
    fn try_from_range_rejects_inverted_range() {
        assert_eq!(Span::try_from(10u32..5u32), Err(TryFromRangeError(())));
        assert_eq!(Span::try_from(10usize..5usize), Err(TryFromRangeError(())));
    }

    #[test]
    fn try_from_range_error_displays_reason() {
        assert!(TryFromRangeError(()).to_string().contains("u32::MAX"));
    }

    #[test]
    fn combining_spans() {
        let a = Span::new(2, 5);
        let b = Span::new(10, 15);

        assert_eq!(a.to(b), Span::new(2, 15));
        assert_eq!(a.join(b), Span::new(2, 15));
        assert_eq!(b.join(a), Span::new(2, 15));
    }

    #[test]
    fn contains() {
        let outer = Span::new(1, 10);

        assert!(outer.contains(Span::new(3, 8)));
        assert!(outer.contains(outer));
        assert!(!Span::new(3, 8).contains(outer));
        assert!(!outer.contains(Span::new(0, 4)));
    }

    #[test]
    fn intersects() {
        let outer = Span::new(1, 10);

        assert!(outer.intersects(Span::new(3, 8)));
        assert!(outer.intersects(Span::new(0, 4)));
        assert!(!outer.intersects(Span::new(10, 14)));
        assert!(!outer.intersects(Span::new(12, 15)));
    }

    #[test]
    fn touches() {
        let outer = Span::new(1, 10);

        assert!(outer.touches(Span::new(10, 14)));
        assert!(Span::new(10, 14).touches(outer));
        assert!(!outer.touches(Span::new(0, 4)));
        assert!(!outer.touches(Span::new(12, 15)));
    }

    #[test]
    fn empty_span_relations() {
        let outer = Span::new(1, 10);

        // An empty span is contained at any offset within `outer`, including
        // the ends, but only intersects strictly inside.
        assert!(outer.contains(Span::new(1, 1)));
        assert!(outer.contains(Span::new(10, 10)));
        assert!(outer.intersects(Span::new(5, 5)));
        assert!(!outer.intersects(Span::new(1, 1)));
        assert!(!outer.intersects(Span::new(10, 10)));

        // An empty span at the seam touches, but one in the middle does not.
        assert!(outer.touches(Span::new(10, 10)));
        assert!(!outer.touches(Span::new(5, 5)));
    }

    #[test]
    fn display_formatting() {
        assert_eq!(Span::new(12, 42).to_string(), "12..42");
    }

    #[test]
    #[should_panic(expected = "span start cannot be greater than end")]
    fn new_panics_on_inverted_span() {
        let _ = Span::new(10, 5);
    }

    #[test]
    #[expect(clippy::reversed_empty_ranges, reason = "the test needs an inverted range")]
    #[should_panic(expected = "span start cannot be greater than end")]
    fn from_range_panics_on_inverted_range() {
        let _ = Span::from_range(10..5);
    }

    #[test]
    #[should_panic(expected = "span start cannot be greater than end")]
    fn to_panics_when_start_follows_other_end() {
        let _ = Span::new(10, 12).to(Span::new(2, 5));
    }
}
