use atom_syndication::{
    ContentBuilder, Entry, EntryBuilder, Feed, FeedBuilder, FixedDateTime, LinkBuilder,
    PersonBuilder, TextBuilder,
};
use pulldown_cmark::{Parser, html};
use rss::{ChannelBuilder, GuidBuilder, ItemBuilder};

use crate::models::Puzzle;

fn markdown_to_html(markdown: &str) -> String {
    let parser = Parser::new(markdown);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

fn build_content_html(p: &Puzzle, anonymize_name: &str) -> String {
    let author_line = format!("<p>出題者: {}</p>", p.display_name(anonymize_name));

    if let Some(yami_label) = p.yami_label() {
        format!("<p>【{}】</p>\n{}", yami_label, author_line,)
    } else {
        format!("{}\n{}", markdown_to_html(&p.content), author_line,)
    }
}

pub fn build_rss_channel(puzzles: &[Puzzle], anonymize_name: &str) -> rss::Channel {
    let items: Vec<_> = puzzles
        .iter()
        .map(|p| {
            ItemBuilder::default()
                .title(Some(p.display_title()))
                .link(Some(p.url()))
                .content(Some(build_content_html(p, anonymize_name)))
                .author(Some(p.display_name(anonymize_name)))
                .pub_date(p.parsed_created().map(|dt| dt.to_rfc2822()))
                .guid(
                    GuidBuilder::default()
                        .value(p.url())
                        .permalink(true)
                        .build(),
                )
                .build()
        })
        .collect();

    ChannelBuilder::default()
        .title("CindyThink Puzzles".to_string())
        .link("https://www.cindythink.com".to_string())
        .description("Latest puzzles from CindyThink".to_string())
        .items(items)
        .build()
}

pub fn build_atom_feed(puzzles: &[Puzzle], anonymize_name: &str) -> Feed {
    let entries: Vec<Entry> = puzzles
        .iter()
        .map(|p| {
            EntryBuilder::default()
                .id(p.url())
                .title(TextBuilder::default().value(p.display_title()).build())
                .link(
                    LinkBuilder::default()
                        .href(p.url())
                        .rel("alternate")
                        .build(),
                )
                .published(p.parsed_created())
                .updated(
                    p.parsed_modified()
                        .or_else(|| p.parsed_created())
                        .unwrap_or_else(|| {
                            FixedDateTime::from(
                                chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00Z")
                                    .unwrap(),
                            )
                        }),
                )
                .author(
                    PersonBuilder::default()
                        .name(p.display_name(anonymize_name))
                        .build(),
                )
                .content(
                    ContentBuilder::default()
                        .content_type("html".to_string())
                        .value(Some(build_content_html(p, anonymize_name)))
                        .build(),
                )
                .build()
        })
        .collect();

    FeedBuilder::default()
        .title(TextBuilder::default().value("CindyThink Puzzles").build())
        .id("https://www.cindythink.com".to_string())
        .link(
            LinkBuilder::default()
                .href("https://www.cindythink.com")
                .rel("alternate")
                .build(),
        )
        .link(
            LinkBuilder::default()
                .href("https://www.cindythink.com")
                .rel("self")
                .build(),
        )
        .entries(entries)
        .build()
}
