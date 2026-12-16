use crate::translation::Scene;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use regex::Regex;
use std::{fmt::Write, ops::Range, sync::LazyLock};

pub static COMMIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
    r"^(?:feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(?:\([^()\r\n]+\))?!?:[ \t]+"
).unwrap());

static PREFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(
    r"^(?://[/!]?|/\*+!?|\* |<!--|# |[-+>] |#{1,6} |[0-9]+[.)] )\s*"
).unwrap());
static CODE_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
    r"^(?:(?:const|let|var|async function|function|export|import|class|fn|pub|use|def|return|throw|package|interface|type|await|public|private|if|for|while)\s+.+[=;{}()]|",
    r"(?:npm|pnpm|yarn|cargo|git|curl|pip|docker) (?:\S+\s+)*(?:-\S+|[^\s]*[/=@:]\S*)|",
    r"(?:git (?:checkout|switch|push|pull|add|merge|reset|rebase|restore|branch)|(?:npm|pnpm|yarn|pip|cargo) (?:add|install|remove|run)|docker (?:run|build|compose))\s|",
    r"at (?:async )?(?:.*\(|\S+:\d+)|File .+, line \d+|",
    r"[A-Za-z_.$][\w.$]*\([^)]*\);? *$|[\x22'][^' \x22]+[\x22']\s*:|[A-Za-z_][\w.]*\s*=\s*.+)"
)).unwrap());

// Whitespace, paths, templates and source identifiers are never rewritten by the model.
static PROTECTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
    r"https?://[^\s<>()]+|(?:[A-Za-z]:\\|\.{0,2}/)[A-Za-z0-9_./\\{}:?=&%-]+|",
    r"(?:GET|HEAD|POST|PUT|PATCH|DELETE|OPTIONS)\s+/\S*|",
    r"^(?:npm|pnpm|yarn|cargo|git|pip|docker) [a-zA-Z0-9_.-]+|",
    r"\x60+[^\x60\n]*\x60+|\{\{.*?\}\}|\$?\{[\w.:-]+\}|%(?:\d+\$)?[sdfi]|",
    r"(?-u:\b)[A-Za-z_$][A-Za-z0-9_$.]*\([^()\r\n]*\)|",
    r"(?-u:\b)(?:[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)+(?::\d+)*|",
    r"[A-Za-z0-9]*_[A-Za-z0-9_]+|[a-zA-Z0-9]*[a-z0-9][A-Z][a-zA-Z0-9]*|",
    r"[A-Z][A-Za-z0-9]*(?:Error|Exception)|",
    r"[A-Z]{2,}[A-Z0-9_-]*|[A-Za-z]+\d+[A-Za-z_0-9]*)(?-u:\b)|",
    r"@[A-Za-z]+\s+[a-zA-Z_$][\w$]*|[ \t]{2,}|\t|⟦\d+⟧"
)).unwrap());
static SLOT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"⟦(\d+)⟧").unwrap());

struct Line<'a> {
    range: Range<usize>,
    tokens: Vec<&'a str>,
}

#[derive(Default)]
pub struct Plan<'a> {
    lines: Vec<Line<'a>>,
    pub texts: Vec<String>,
}

#[derive(Default)]
pub struct TextStats {
    pub lines: usize,
    pub han: usize,
    pub latin: usize,
}

// Parse source offsets instead of rendering Markdown again. Only prose can be edited.
fn prose(source: &str, scene: Scene) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    if matches!(scene, Scene::Comment | Scene::Error) {
        // Preserve indented comments and HTML comments, but never send fenced examples.
        let mut start = 0;
        for (event, range) in Parser::new(source).into_offset_iter() {
            if let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) = event {
                if start < range.start { ranges.push(start..range.start); }
                start = range.end;
            }
        }
        if start < source.len() { ranges.push(start..source.len()); }
        return ranges;
    }
    let mut in_code = false;
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => in_code = true,
            Event::End(TagEnd::CodeBlock) => in_code = false,
            Event::Text(_) if !in_code => ranges.push(range),
            _ => {}
        }
    }
    ranges
}

impl<'a> Plan<'a> {
    // The preview only needs counts. Keep the per-line text and borrowed tokens for submission only.
    pub fn scan(source: &'a str, scene: Scene, mut plan: Option<&mut Self>) -> TextStats {
        let mut stats = TextStats::default();
        let spans = prose(source, scene);
        let mut cursor = 0;
        let mut offset = 0;
        let mut editable = Vec::<Range<usize>>::new();
        let mut masked = String::new();
        let mut tokens = Vec::new();
        for raw in source.split_inclusive('\n') {
            let start = offset + raw.len() - raw.trim_start().len();
            offset += raw.len();
            while cursor < spans.len() && spans[cursor].end <= start { cursor += 1; }
            if cursor == spans.len() { break; }
            if spans[cursor].start >= offset { continue; }
            let line = raw.trim();
            if line.is_empty() || CODE_LINE.is_match(line) { continue; }
            let prefix = COMMIT.find(line).or_else(|| PREFIX.find(line)).map_or(0, |m| m.end());
            let end = start + line.trim_end_matches("*/").trim_end_matches("-->").trim_end().len();
            let begin = start + prefix;
            if begin >= end { continue; }
            while cursor < spans.len() && spans[cursor].end <= begin { cursor += 1; }
            editable.clear();
            for s in spans[cursor..].iter().take_while(|s| s.start < end) {
                let seg = s.start.max(begin)..s.end.min(end);
                if let Some(last) = editable.last_mut().filter(|r| r.end == seg.start) {
                    last.end = seg.end;
                } else { editable.push(seg); }
            }
            if editable.is_empty() { continue; }
            masked.clear();
            tokens.clear();
            let mut pos = begin;
            let mut keep = |out: &mut String, text: &'a str| {
                if plan.is_some() && !text.is_empty() {
                    write!(out, "⟦{}⟧", tokens.len()).unwrap();
                    tokens.push(text);
                }
            };
            for seg in &editable {
                keep(&mut masked, &source[pos..seg.start]);
                pos = seg.start;
                for m in PROTECTED.find_iter(&source[seg.clone()]) {
                    masked.push_str(&source[pos..seg.start + m.start()]);
                    keep(&mut masked, m.as_str());
                    pos = seg.start + m.end();
                }
                masked.push_str(&source[pos..seg.end]);
                pos = seg.end;
            }
            keep(&mut masked, &source[pos..end]);
            let mut has_text = false;
            for c in masked.chars() {
                if c.is_ascii_alphabetic() { stats.latin += 1; }
                else if ('\u{3400}'..='\u{9fff}').contains(&c) { stats.han += 1; }
                if !has_text { has_text = c.is_alphabetic(); }
            }
            if !has_text { continue; }
            stats.lines += 1;
            if let Some(plan) = plan.as_deref_mut() {
                plan.texts.push(std::mem::take(&mut masked));
                plan.lines.push(Line { range: begin..end, tokens: std::mem::take(&mut tokens) });
            }
        }
        stats
    }

    #[cfg(test)]
    pub fn new(source: &'a str, scene: Scene) -> Self {
        let mut plan = Self::default();
        Self::scan(source, scene, Some(&mut plan));
        plan
    }

    pub fn restore(&self, source: &str, values: Vec<String>) -> Result<String, String> {
        if values.len() != self.lines.len() { return Err("译文行数不一致，请重试或分段翻译".into()); }
        let mut result = String::with_capacity(source.len());
        let mut pos = 0;
        for (line, value) in self.lines.iter().zip(values) {
            let value = value.trim();
            const INVALID: &str = "模型改变了代码占位符或换行，已拦截该译文。请重试或分段翻译";
            if value.is_empty() || value.contains(['\r', '\n']) || value.starts_with("\x60\x60\x60") {
                return Err(INVALID.into());
            }
            result.push_str(&source[pos..line.range.start]);
            let mut slots = SLOT.find_iter(value);
            let mut last = 0;
            for (i, token) in line.tokens.iter().enumerate() {
                let slot = slots.next().ok_or(INVALID)?;
                if slot.as_str() != format!("⟦{i}⟧") { return Err(INVALID.into()); }
                result.push_str(&value[last..slot.start()]);
                result.push_str(token);
                last = slot.end();
            }
            if slots.next().is_some() { return Err(INVALID.into()); }
            result.push_str(&value[last..]);
            pos = line.range.end;
        }
        result.push_str(&source[pos..]);
        Ok(result)
    }
}
