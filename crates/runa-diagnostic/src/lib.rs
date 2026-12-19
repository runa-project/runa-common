//! Rendering of diagnostic messages as annotated source snippets.
//!
//! [`Diagnostic`] pairs a message and a byte [`Span`] with the source text it
//! refers to, and renders an annotated snippet.
//!
//! # Examples
//!
//! ```
//! use runa_diagnostic::{Diagnostic, Span};
//!
//! let report = Diagnostic::new("let x = ;", "expected expression", Span::new(8, 9))
//!     .with_path("main.rs")
//!     .to_string();
//!
//! assert!(report.contains("main.rs"));
//! assert!(report.contains("expected expression"));
//! ```

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

use core::fmt::{self, Display};
use core::ops::Range;

use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet};
pub use runa_span::Span;

/// A diagnostic message paired with its source text, optional origin path, and span.
///
/// The diagnostic is always rendered at the error level.
#[derive(Clone, Debug)]
pub struct Diagnostic<'a> {
    path: Option<&'a str>,
    source: &'a str,
    message: &'a str,
    span: Span,
}

impl<'a> Diagnostic<'a> {
    /// Creates a diagnostic with `message` for `span` in `source`.
    #[inline]
    #[must_use]
    pub const fn new(source: &'a str, message: &'a str, span: Span) -> Self {
        Self { path: None, source, message, span }
    }

    /// Attaches an origin path to be displayed in the snippet header.
    #[inline]
    #[must_use]
    pub const fn with_path(self, path: &'a str) -> Self {
        Self { path: Some(path), ..self }
    }

    /// Renders the diagnostic without ANSI styling.
    #[must_use]
    pub fn render_plain(&self) -> String {
        self.render(&Renderer::plain())
    }

    /// Renders the diagnostic with ANSI styling.
    #[must_use]
    pub fn render_styled(&self) -> String {
        self.render(&Renderer::styled())
    }

    /// Renders the diagnostic using `renderer`.
    fn render(&self, renderer: &Renderer) -> String {
        let range = widen_to_char_boundaries(self.source, self.span);
        let report = &[Level::ERROR.primary_title(self.message).element(
            Snippet::source(self.source)
                .path(self.path)
                .annotation(AnnotationKind::Primary.span(range)),
        )];

        renderer.render(report)
    }
}

impl Display for Diagnostic<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render_plain())
    }
}

/// Widens `span` to the nearest UTF-8 character boundaries of `text`.
fn widen_to_char_boundaries(text: &str, span: Span) -> Range<usize> {
    let range = span.range_usize();
    floor_char_boundary(text, range.start)..ceil_char_boundary(text, range.end)
}

/// The largest character boundary of `text` that is at most `offset`.
fn floor_char_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// The smallest character boundary of `text` that is at least `offset`.
fn ceil_char_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset += 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    // `🦀` occupies bytes 3..7.
    const SOURCE: &str = "fn 🦀() {}";

    fn report(source: &str, span: Span) -> String {
        Diagnostic::new(source, "expected expression", span).with_path("main.rs").to_string()
    }

    #[test]
    fn a_span_inside_a_character_covers_the_whole_character() {
        assert_eq!(widen_to_char_boundaries(SOURCE, Span::new(5, 5)), 3..7);
        assert_eq!(widen_to_char_boundaries(SOURCE, Span::new(4, 6)), 3..7);
        assert_eq!(widen_to_char_boundaries(SOURCE, Span::new(3, 4)), 3..7);
    }

    #[test]
    fn a_span_on_boundaries_is_unchanged() {
        assert_eq!(widen_to_char_boundaries(SOURCE, Span::new(3, 7)), 3..7);
    }

    #[test]
    fn a_span_past_the_end_is_clamped() {
        let end = SOURCE.len();

        assert_eq!(widen_to_char_boundaries(SOURCE, Span::new(100, 200)), end..end);
    }

    #[test]
    fn an_empty_span_at_the_end_is_unchanged() {
        let end = SOURCE.len();

        assert_eq!(widen_to_char_boundaries(SOURCE, Span::at(end)), end..end);
    }

    #[test]
    fn the_report_names_the_error_and_the_file() {
        let report = report("let x = ;", Span::new(8, 9));

        assert!(report.contains("expected expression"), "{report}");
        assert!(report.contains("main.rs"), "{report}");
    }

    #[test]
    fn an_empty_span_at_the_end_still_renders() {
        let report = report("let x = ;", Span::new(9, 9));

        assert!(report.contains("expected expression"), "{report}");
    }

    #[test]
    fn an_out_of_bounds_span_still_renders() {
        assert_ne!(report("let x = ;", Span::new(100, 200)), "");
    }
}
