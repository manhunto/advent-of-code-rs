use crate::aoc::client;
use crate::aoc::file_system::{puzzle_path, read_puzzle, write_puzzle};
use crate::aoc::puzzle_day::PuzzleDay;
use anyhow::{Context, bail};
use regex::Regex;
use std::sync::LazyLock;

static ARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<article class="day-desc">(.*?)</article>"#).unwrap());
static CODE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<pre><code>(.*?)</code></pre>").unwrap());
static EMPHASIZED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<code><em>([^<]*)</em></code>|<em><code>([^<]*)</code></em>").unwrap()
});
static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<h2>--- Day \d+: (.*?) ---</h2>").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());

pub fn show_examples(puzzle_day: PuzzleDay, refresh: bool) -> anyhow::Result<()> {
    let day = puzzle_day.day_number().to_string();
    let year = puzzle_day.year();

    let html = match read_puzzle(&day, year) {
        Ok(html) if !refresh => html,
        _ => {
            let client = client(puzzle_day.day_number(), year)?;
            if !client.day_unlocked() {
                println!("Day not unlocked yet.");
                return Ok(());
            }
            let html = client.get_puzzle_html().context(
                "Failed to fetch puzzle. Is the session cookie valid? Run: task session",
            )?;
            if !is_logged_in(&html) {
                bail!("Got the logged-out puzzle page (session expired?). Run: task session");
            }
            write_puzzle(&day, year, &html).context("Failed to cache puzzle")?;
            html
        }
    };

    println!("Cached: {}", puzzle_path(&day, year));
    if let Some(title) = parse_title(&html) {
        println!("Title: {title}");
    }

    let parts = parse_parts(&html);
    if parts.is_empty() {
        println!("No examples found.");
    }

    for (i, part) in parts.iter().enumerate() {
        println!("--- Part {} ---", i + 1);
        for (j, block) in part.code_blocks.iter().enumerate() {
            println!("[block {j}]\n{block}");
        }
        println!("[emphasized] {}", part.emphasized.join(" | "));
    }

    Ok(())
}

#[derive(Debug, PartialEq)]
struct PartExamples {
    code_blocks: Vec<String>,
    emphasized: Vec<String>,
}

fn parse_parts(html: &str) -> Vec<PartExamples> {
    ARTICLE
        .captures_iter(html)
        .map(|article| {
            let body = &article[1];
            let code_blocks = CODE_BLOCK
                .captures_iter(body)
                .map(|c| {
                    let block = decode_html(&c[1]);
                    block
                        .strip_suffix('\n')
                        .map(str::to_string)
                        .unwrap_or(block)
                })
                .collect();
            let emphasized = EMPHASIZED
                .captures_iter(body)
                .filter_map(|c| c.get(1).or(c.get(2)))
                .map(|m| decode_html(m.as_str()))
                .collect();

            PartExamples {
                code_blocks,
                emphasized,
            }
        })
        .collect()
}

fn parse_title(html: &str) -> Option<String> {
    TITLE.captures(html).map(|c| decode_html(&c[1]))
}

/// The puzzle `<main>` shows login links (`/auth/...`) only to anonymous visitors.
fn is_logged_in(html: &str) -> bool {
    !html.contains(r#"href="/auth/"#)
}

fn decode_html(s: &str) -> String {
    TAG.replace_all(s, "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_PARTS: &str = r#"<main>
<article class="day-desc"><h2>--- Day 1: Trebuchet?! ---</h2>
<p>For example:</p>
<pre><code>1
2
</code></pre>
<p>Sum is <code><em>142</em></code>.</p>
</article>
<p>Your puzzle answer was <code>55</code>.</p>
<article class="day-desc"><h2 id="part2">--- Part Two ---</h2>
<pre><code>x&lt;<em>y</em>
</code></pre>
<p>Now it is <em><code>281</code></em>.</p>
</article>
</main>"#;

    #[test]
    fn decode_html_entities() {
        assert_eq!(
            "a <b> && \"c\" 'd'",
            decode_html("a &lt;b&gt; &amp;&amp; &quot;c&quot; &#39;d&#39;")
        );
        assert_eq!("&lt;", decode_html("&amp;lt;"));
    }

    #[test]
    fn decode_html_strips_em() {
        assert_eq!("123", decode_html("1<em>2</em>3"));
    }

    #[test]
    fn parse_two_parts() {
        let parts = parse_parts(TWO_PARTS);

        assert_eq!(2, parts.len());
        assert_eq!(vec!["1\n2"], parts[0].code_blocks);
        assert_eq!(vec!["142"], parts[0].emphasized);
        assert_eq!(vec!["x<y"], parts[1].code_blocks);
        assert_eq!(vec!["281"], parts[1].emphasized);
    }

    #[test]
    fn parse_only_part_one() {
        let only_first = &TWO_PARTS[..TWO_PARTS.find("<p>Your puzzle").unwrap()];

        assert_eq!(1, parse_parts(only_first).len());
    }

    #[test]
    fn parse_no_articles() {
        assert!(parse_parts("<html></html>").is_empty());
    }

    #[test]
    fn emphasized_answer_after_highlighted_block() {
        let html = r#"<article class="day-desc">
<pre><code><em>#</em>..#
</code></pre>
<p>The answer is <code><em>142</em></code>.</p>
</article>"#;

        let parts = parse_parts(html);

        assert_eq!(vec!["#..#"], parts[0].code_blocks);
        assert_eq!(vec!["142"], parts[0].emphasized);
    }

    #[test]
    fn detects_logged_out_page() {
        assert!(is_logged_in(
            r#"<p>To begin, <a href="1/input">get your puzzle input</a>.</p>"#
        ));
        assert!(!is_logged_in(
            r#"<p>To play, please identify yourself via one of these services:</p><p><a href="/auth/github">[GitHub]</a></p>"#
        ));
    }

    #[test]
    fn parse_title_from_h2() {
        assert_eq!(
            Some(String::from("Trebuchet?!")),
            parse_title("<h2>--- Day 1: Trebuchet?! ---</h2>")
        );
        assert_eq!(None, parse_title("<html></html>"));
    }
}
