use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::BTreeMap;

pub fn sections(body: &str) -> BTreeMap<String, String> {
    Document(body)
        .spans()
        .into_iter()
        .map(|(name, span)| {
            let text = span
                .map(|(start, end)| body[start..end].trim().into())
                .unwrap_or_default();
            (name, text)
        })
        .collect()
}

pub fn check(body: &str) -> (String, usize) {
    let Some(Some((start, end))) = Document(body).spans().remove("acceptance") else {
        return (body.to_string(), 0);
    };
    let positions = unchecked(&body[start..end], start);
    if positions.is_empty() {
        return (body.to_string(), 0);
    }
    let mut bytes = body.as_bytes().to_vec();
    for position in &positions {
        bytes[*position] = b'x';
    }
    let updated = String::from_utf8(bytes).expect("ASCII task marker replacement remains UTF-8");
    (updated, positions.len())
}

struct Document<'a>(&'a str);

impl Document<'_> {
    fn spans(&self) -> BTreeMap<String, Option<(usize, usize)>> {
        let mut result = BTreeMap::new();
        let Some(target) = self.level() else {
            return result;
        };
        let mut current: Option<(String, usize)> = None;
        let mut heading = None;
        let mut quotes = 0;
        for (event, range) in Parser::new(self.0).into_offset_iter() {
            match event {
                Event::Start(Tag::BlockQuote(_)) => quotes += 1,
                Event::End(TagEnd::BlockQuote(_)) => quotes -= 1,
                Event::Start(Tag::Heading { level, .. }) if quotes == 0 && level == target => {
                    flush(&mut result, &mut current, range.start);
                    heading = Some(String::new());
                }
                Event::Text(text) | Event::Code(text) if quotes == 0 => {
                    append(&mut heading, &text);
                }
                Event::End(TagEnd::Heading(level)) if quotes == 0 && level == target => {
                    current = heading
                        .take()
                        .map(|name| (name.trim().to_ascii_lowercase(), range.end));
                }
                _ => {}
            }
        }
        flush(&mut result, &mut current, self.0.len());
        result
    }

    fn level(&self) -> Option<HeadingLevel> {
        let mut found = None;
        let mut quotes = 0;
        for event in Parser::new(self.0) {
            match event {
                Event::Start(Tag::BlockQuote(_)) => quotes += 1,
                Event::End(TagEnd::BlockQuote(_)) => quotes -= 1,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                }) if quotes == 0 => return Some(HeadingLevel::H2),
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H3,
                    ..
                }) if quotes == 0 => found = Some(HeadingLevel::H3),
                _ => {}
            }
        }
        found
    }
}

fn unchecked(section: &str, base: usize) -> Vec<usize> {
    let mut positions = Vec::new();
    let mut quotes = 0;
    for (event, range) in Parser::new_ext(section, Options::ENABLE_TASKLISTS).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes -= 1,
            Event::TaskListMarker(false) if quotes == 0 => {
                let offset = marker(&section.as_bytes()[range.clone()]);
                positions.extend(offset.map(|index| base + range.start + index));
            }
            _ => {}
        }
    }
    positions
}

fn marker(bytes: &[u8]) -> Option<usize> {
    (bytes == b"[ ]").then_some(1)
}

fn append(heading: &mut Option<String>, text: &str) {
    if let Some(name) = heading {
        name.push_str(text);
    }
}

fn flush(
    result: &mut BTreeMap<String, Option<(usize, usize)>>,
    current: &mut Option<(String, usize)>,
    end: usize,
) {
    if let Some((name, start)) = current.take() {
        insert(result, name, (start, end));
    }
}

fn insert(
    result: &mut BTreeMap<String, Option<(usize, usize)>>,
    name: String,
    span: (usize, usize),
) {
    use std::collections::btree_map::Entry;
    match result.entry(name) {
        Entry::Vacant(entry) => {
            entry.insert(Some(span));
        }
        Entry::Occupied(mut entry) => {
            *entry.get_mut() = None;
        }
    }
}

pub fn checkboxes(section: &str) -> (usize, usize) {
    let mut total = 0;
    let mut open = 0;
    let mut quotes = 0;
    for event in Parser::new_ext(section, Options::ENABLE_TASKLISTS) {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes -= 1,
            Event::TaskListMarker(checked) if quotes == 0 => {
                total += 1;
                open += usize::from(!checked);
            }
            _ => {}
        }
    }
    (total, open)
}
