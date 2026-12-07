use std::ops::Range;

use super::Meaning;

// Both renderers borrow the same immutable tree for the lifetime of a projection.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Owner(*const Meaning);

impl From<&Meaning> for Owner {
    fn from(node: &Meaning) -> Self {
        Self(node)
    }
}

#[derive(Clone, Default)]
pub(super) struct Phrase {
    pub text: String,
    pub marks: Vec<(Range<usize>, Owner)>,
}

impl From<&str> for Phrase {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl From<&String> for Phrase {
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<String> for Phrase {
    fn from(text: String) -> Self {
        Self {
            text,
            marks: Vec::new(),
        }
    }
}

impl Phrase {
    pub fn push(&mut self, phrase: impl Into<Self>) {
        let phrase = phrase.into();
        let offset = self.text.len();
        self.text.push_str(&phrase.text);
        self.marks.extend(
            phrase
                .marks
                .into_iter()
                .map(|(range, owner)| (range.start + offset..range.end + offset, owner)),
        );
    }

    pub fn join(parts: impl IntoIterator<Item = Self>, separator: &str) -> Self {
        let mut parts = parts.into_iter();
        let mut output = parts.next().unwrap_or_default();
        for part in parts {
            output.push(separator);
            output.push(part);
        }
        output
    }

    pub fn tag(mut self, owner: impl Into<Owner>) -> Self {
        let owner = owner.into();
        let gaps = self
            .marks
            .iter()
            .map(|(range, _)| range.clone())
            .collect::<Vec<_>>();
        let mut start = 0;
        for range in gaps
            .into_iter()
            .chain(std::iter::once(self.text.len()..self.text.len()))
        {
            let gap = &self.text[start..range.start];
            let end = start + gap.trim_end().len();
            start += gap.len() - gap.trim_start().len();
            if start < end {
                self.marks.push((start..end, owner));
            }
            start = range.end;
        }
        self.marks.sort_unstable_by_key(|(range, _)| range.start);
        self
    }

    pub fn suffix(&self, start: usize) -> Self {
        self.slice(start..self.text.len())
    }

    pub fn slice(&self, bounds: Range<usize>) -> Self {
        Self {
            text: self.text[bounds.clone()].into(),
            marks: self
                .marks
                .iter()
                .filter_map(|(range, owner)| {
                    let start = range.start.max(bounds.start);
                    let end = range.end.min(bounds.end);
                    (start < end).then(|| (start - bounds.start..end - bounds.start, *owner))
                })
                .collect(),
        }
    }

    pub fn trim(&self) -> Self {
        if self.text.trim().is_empty() {
            return Self::default();
        }
        self.slice(self.text.len() - self.text.trim_start().len()..self.text.trim_end().len())
    }

    pub fn trim_end(&self) -> Self {
        self.slice(0..self.text.trim_end().len())
    }

    pub fn capitalize(mut self) -> Self {
        if let Some(first) = self.text.chars().next() {
            let uppercase = first.to_uppercase().collect::<String>();
            let original_len = first.len_utf8();
            let adjust = |offset: usize| {
                if offset == 0 {
                    0
                } else {
                    offset - original_len + uppercase.len()
                }
            };
            self.text.replace_range(..original_len, &uppercase);
            for (range, _) in &mut self.marks {
                *range = adjust(range.start)..adjust(range.end);
            }
        }
        self
    }
}

macro_rules! phrase {
    ($($part:expr),* $(,)?) => {{
        let mut output = $crate::engine::phrase::Phrase::default();
        $(output.push($part);)*
        output
    }};
}

pub(super) use phrase;
