//! Trim messages to fit the model's context window.
//!
//! Rules:
//!   1. Keep the system prompts at the front.
//!   2. Always keep the last message (current user turn) intact.
//!   3. Reserve `max_tokens` for the response.
//!   4. Drop the oldest non-system messages until we fit.
//!   5. Last resort: truncate the current message's content.

use once_cell::sync::Lazy;
use tiktoken_rs::{cl100k_base, CoreBPE};

use super::ChatMessage;

const PER_MESSAGE_OVERHEAD: usize = 4;

static BPE: Lazy<CoreBPE> = Lazy::new(|| cl100k_base().expect("cl100k tokenizer"));

pub fn count_tokens(s: &str) -> usize {
    BPE.encode_with_special_tokens(s).len()
}

/// How many tokens this text may cost on ANY model we talk to.
///
/// `count_tokens` counts the way one model family does, which packs up to
/// three digits into a token. Qwen and others spend one token on every
/// digit: a page of prices and article numbers measured 7,400 here and
/// 11,089 on the model server. Use this one wherever being too low means
/// the server refuses the request.
pub fn count_tokens_upper(s: &str) -> usize {
    let mut extra = 0usize;
    let mut run = 0usize;
    for b in s.bytes().chain(std::iter::once(b' ')) {
        if b.is_ascii_digit() {
            run += 1;
        } else {
            extra += run - run.div_ceil(3);
            run = 0;
        }
    }
    let n = count_tokens(s) + extra;
    n + n / 32
}

/// `estimate_messages` on the safe side, with the model's own tool calls
/// counted too: they are sent back to it in every later request.
pub fn estimate_messages_upper(messages: &[ChatMessage]) -> usize {
    messages
        .iter()
        .map(|m| {
            let calls: usize = match m {
                ChatMessage::Assistant { tool_calls, .. } => tool_calls
                    .iter()
                    .map(|c| {
                        count_tokens_upper(&c.function.name)
                            + count_tokens_upper(&c.function.arguments)
                            + 2 * PER_MESSAGE_OVERHEAD
                    })
                    .sum(),
                _ => 0,
            };
            count_tokens_upper(m.content()) + calls + PER_MESSAGE_OVERHEAD
        })
        .sum::<usize>()
        + 2
}

pub fn estimate_messages(messages: &[ChatMessage]) -> usize {
    messages
        .iter()
        .map(|m| count_tokens(m.content()) + PER_MESSAGE_OVERHEAD)
        .sum::<usize>()
        + 2
}

pub fn trim_to_fit(messages: &mut Vec<ChatMessage>, budget: usize) {
    let budget = budget.max(512);

    // Tokenize each message ONCE up front. The previous loop called
    // `estimate_messages` (a full BPE encode of every message) on every
    // iteration, so dropping K messages from N re-encoded O(N·K) bodies —
    // the dominant cost of a long-thread turn. A per-message cost vector
    // kept in lock-step with `messages` makes the trim O(N): removing a
    // message just subtracts its precomputed cost. Token cost of a message
    // is invariant under removal of *other* messages, so the result is
    // identical (same messages dropped, same order).
    let mut costs: Vec<usize> = messages
        .iter()
        .map(|m| count_tokens(m.content()) + PER_MESSAGE_OVERHEAD)
        .collect();
    let mut total: usize = costs.iter().sum::<usize>() + 2;

    if total <= budget {
        return;
    }

    let mut i = 0;
    while total > budget && messages.len() > 2 {
        let last_idx = messages.len().saturating_sub(1);
        let is_system = matches!(messages.get(i), Some(ChatMessage::System { .. }));
        if i == last_idx || is_system {
            i += 1;
            if i >= messages.len() {
                break;
            }
            continue;
        }
        messages.remove(i);
        total -= costs.remove(i);
    }

    if total > budget {
        if let Some(last) = messages.last_mut() {
            let content = match last {
                ChatMessage::System { content } => content,
                ChatMessage::User { content, .. } => content,
                ChatMessage::Assistant { content, .. } => content,
                ChatMessage::Tool { content, .. } => content,
            };
            let allowed = (budget.saturating_sub(128) * 3).max(512);
            if content.chars().count() > allowed {
                *content = content.chars().take(allowed).collect();
                content.push_str("\n…(truncated)");
            }
        }
    }
}

#[cfg(test)]
mod upper_tests {
    use super::*;

    /// A shop page of this shape measured 7,400 with `count_tokens` and
    /// 11,089 on the model server (Qwen, one token per digit).
    #[test]
    fn every_digit_counts() {
        let page = "no. 48213377 $ 19.95\n".repeat(200);
        let digits = page.bytes().filter(u8::is_ascii_digit).count();
        assert!(count_tokens_upper(&page) > digits);
        assert!(count_tokens_upper(&page) as f64 > count_tokens(&page) as f64 * 1.4);
    }

    #[test]
    fn prose_is_hardly_affected() {
        let prose = "The library opens at nine and closes in the evening. ".repeat(50);
        let (n, upper) = (count_tokens(&prose), count_tokens_upper(&prose));
        assert!(upper >= n && upper <= n + n / 20, "{n} {upper}");
    }

    #[test]
    fn the_models_own_calls_are_counted() {
        let call = |arguments: String| ChatMessage::Assistant {
            content: String::new(),
            tool_calls: vec![crate::context::ToolCall {
                id: "c1".into(),
                r#type: "function".into(),
                function: crate::context::ToolCallFunction { name: "web_search".into(), arguments },
            }],
        };
        let short = estimate_messages_upper(&[call("{}".into())]);
        let long = estimate_messages_upper(&[call("tea ".repeat(200))]);
        assert!(long > short + 150, "{short} {long}");
    }
}
