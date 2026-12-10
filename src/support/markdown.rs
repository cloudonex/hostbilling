//! Markdown written in the admin editors (`components/MarkdownEditor`): product and group descriptions,
//! announcements, page text blocks, customer instructions and welcome emails.
//!
//! Markdown is what gets stored; it becomes HTML only when shown, always through the same sanitizer as
//! other admin-written HTML. Older content saved as HTML still renders, because markdown passes HTML through.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

use crate::support::blocks::sanitize_html;

/// Safe HTML for some markdown. Headings start at `<h2>`, since the page title is the `<h1>`.
pub fn to_html(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Event::Start(Tag::Heading {
            level: page_level(level),
            id,
            classes,
            attrs,
        }),
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(page_level(level))),
        // A single line break inside a paragraph is kept, as people expect from a text box.
        Event::SoftBreak => Event::HardBreak,
        other => other,
    });

    let mut output = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut output, events);

    sanitize_html(&output)
}

/// Like `to_html`, but `None` for blank text.
pub fn to_html_option(markdown: Option<&str>) -> Option<String> {
    markdown.map(str::trim).filter(|text| !text.is_empty()).map(to_html)
}

/// Readable plain text, for the text part of emails and previews.
pub fn to_text(markdown: &str) -> String {
    let mut text = String::new();
    for event in Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        match event {
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            Event::SoftBreak | Event::HardBreak => text.push('\n'),
            Event::Start(Tag::Item) => text.push_str("• "),
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock | TagEnd::TableRow,
            ) => {
                text.push('\n');
            }
            Event::End(TagEnd::TableCell) => text.push('\t'),
            Event::Start(Tag::Link { dest_url, .. }) if dest_url.starts_with("http") => {
                text.push_str(&format!("{dest_url} "));
            }
            _ => {}
        }
    }

    text.trim().to_owned()
}

fn page_level(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 | HeadingLevel::H2 => HeadingLevel::H2,
        HeadingLevel::H3 => HeadingLevel::H3,
        _ => HeadingLevel::H4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_becomes_safe_html() {
        assert_eq!(
            to_html("# Title\n\nSome **bold** and [a link](https://example.com).\n\n- one\n- two"),
            "<h2>Title</h2>\n<p>Some <strong>bold</strong> and <a href=\"https://example.com\" rel=\"noopener noreferrer\">a link</a>.</p>\n<ul>\n<li>one</li>\n<li>two</li>\n</ul>\n"
        );
        assert_eq!(to_html("<script>alert(1)</script>Hi"), "Hi");
        assert_eq!(
            to_html("[x](javascript:alert(1))"),
            "<p><a rel=\"noopener noreferrer\">x</a></p>\n"
        );
    }

    #[test]
    fn older_html_content_still_renders() {
        assert_eq!(to_html("<p>Hello <b>there</b></p>"), "<p>Hello <b>there</b></p>");
    }

    #[test]
    fn tables_and_line_breaks_are_kept() {
        let html = to_html("| Plan | Price |\n| --- | --- |\n| Basic | $1 |\n\nline one\nline two");
        assert!(html.contains("<table>") && html.contains("<td>Basic</td>"), "{html}");
        assert!(html.contains("line one<br>"), "{html}");
    }

    #[test]
    fn plain_text_for_emails() {
        assert_eq!(to_text("## Hi\n\n- one\n- **two**"), "Hi\n• one\n• two");
    }
}
