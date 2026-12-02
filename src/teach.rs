//! Lesson generation: one topic, topic planning from a question, and parallel batches.

use crate::ai;
use crate::db;
use crate::prompts;
use crate::state::{Lesson, LessonMeta, Settings};
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Bundles the reactive signals generation needs, avoiding a 9-argument signature.
/// `Signal` is `Copy`, so the whole context is cheaply copyable into closures.
#[derive(Clone, Copy)]
pub struct TeachCtx {
    pub generating: Signal<bool>,
    pub status_message: Signal<String>,
    pub settings: Signal<Settings>,
    pub lessons: Signal<Vec<LessonMeta>>,
    pub current_id: Signal<Option<String>>,
    pub home_open: Signal<bool>,
    pub last_generated: Signal<Option<Lesson>>,
    pub active_lesson: Signal<Option<Lesson>>,
    /// Topics with a generation in flight; the sidebar lists them as placeholder rows.
    pub pending_lessons: Signal<Vec<String>>,
}

/// Marks the UI busy and starts the elapsed-seconds ticker behind the status line.
/// The ticker self-terminates when the generation gate clears.
fn begin(mut generating: Signal<bool>, mut status_message: Signal<String>, base: String) {
    generating.set(true);
    status_message.set(format!("{base}..."));
    spawn(async move {
        let mut elapsed = 0u64;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            elapsed += 2;
            if !*generating.read() {
                break;
            }
            status_message.set(format!("{base} — {elapsed}s elapsed"));
        }
    });
}

/// Generates one lesson for `topic`. Each stage reports a user-ready message on failure.
async fn generate_lesson(s: &Settings, topic: &str) -> Result<Lesson, String> {
    let messages = vec![
        ai::AgChatMsg {
            role: "system".to_string(),
            content: prompts::lesson_system_prompt(s.domain).to_string(),
        },
        ai::AgChatMsg {
            role: "user".to_string(),
            content: prompts::lesson_user_prompt(topic),
        },
    ];
    let reply = ai::complete(s, &messages, Some(8192), Some(180))
        .await
        .map_err(|e| format!("Generation failed: {e}"))?;
    let mut lesson = crate::lesson_parse::parse_lesson_response(&reply, topic)
        .map_err(|e| format!("Parse error: {e}"))?;
    lesson.domain = s.domain;
    Ok(lesson)
}

/// Generates and persists one lesson; a lesson the library refused to store is never shown.
async fn generate_and_save(s: &Settings, topic: &str) -> Result<(Lesson, LessonMeta), String> {
    let lesson = generate_lesson(s, topic).await?;
    db::save_lesson(&lesson).map_err(|e| format!("Failed to save lesson: {e}"))?;
    Ok((lesson.clone(), lesson.to_meta()))
}

pub fn do_teach(ctx: &TeachCtx, topic: String) {
    begin(
        ctx.generating,
        ctx.status_message,
        format!("Generating lesson on '{topic}'"),
    );
    spawn_one(ctx, topic, true);
}

/// Spawns one lesson-generation task. `clears_generating` is false inside a batch, where
/// only the last finisher clears the gate.
fn spawn_one(ctx: &TeachCtx, topic: String, clears_generating: bool) {
    let s = ctx.settings.read().clone();
    let TeachCtx {
        mut generating,
        mut status_message,
        mut lessons,
        mut current_id,
        mut home_open,
        mut last_generated,
        mut active_lesson,
        mut pending_lessons,
        ..
    } = *ctx;

    pending_lessons
        .write()
        .push(display_topic(&topic).to_string());
    spawn(async move {
        let res = generate_and_save(&s, &topic).await;
        if clears_generating {
            generating.set(false);
        }
        match res {
            Ok((new_lesson, meta)) => {
                lessons.write().push(meta);
                let new_id = new_lesson.id.clone();
                active_lesson.set(Some(new_lesson.clone()));
                last_generated.set(Some(new_lesson));
                current_id.set(Some(new_id));
                home_open.set(false);
                status_message.set("Lesson generated successfully!".to_string());
            }
            Err(err) => {
                eprintln!("[teach] {err}");
                status_message.set(err);
            }
        }
        untrack(pending_lessons, display_topic(&topic));
    });
}

/// Asks the AI to break one question into ~3 focused lesson topics.
pub fn do_suggest(
    ctx: &TeachCtx,
    mut suggestions: Signal<Vec<prompts::TopicSuggestion>>,
    question: String,
) {
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    begin(
        generating,
        status_message,
        format!("Planning lessons for '{question}'"),
    );
    suggestions.set(Vec::new());

    let s = ctx.settings.read().clone();
    spawn(async move {
        let messages = vec![
            ai::AgChatMsg {
                role: "system".to_string(),
                content: prompts::suggest_system_prompt(s.domain).to_string(),
            },
            ai::AgChatMsg {
                role: "user".to_string(),
                content: prompts::suggest_user_prompt(&question),
            },
        ];

        let res = ai::complete(&s, &messages, Some(2048), Some(60)).await;
        match res {
            Ok(reply) => match prompts::parse_suggestions(&reply) {
                Ok(list) => {
                    status_message.set(String::new());
                    suggestions.set(list);
                }
                Err(err) => {
                    eprintln!("[suggest] parse failed: {err}");
                    status_message.set(format!("Could not plan lessons: {err}"));
                }
            },
            Err(e) => {
                status_message.set(format!("Planning failed: {e}"));
            }
        }
        generating.set(false);
    });
}

/// Concurrent generations the Z.AI coding plan takes without a 429 (measured 2026-12-01:
/// 5 clean, 8 got one request rejected). A larger plan queues behind this many permits.
pub const MAX_PARALLEL_GENERATIONS: usize = 5;

/// Generates every suggestion in the plan, at most `MAX_PARALLEL_GENERATIONS` at a time.
/// `generating` clears when the last one finishes; the final status line counts the failures.
pub fn do_generate_all(ctx: &TeachCtx, topics: &[String]) {
    if topics.is_empty() {
        return;
    }
    let mut generating = ctx.generating;
    let mut status_message = ctx.status_message;
    let total = topics.len();
    begin(
        generating,
        status_message,
        format!("Generating {total} lessons, {MAX_PARALLEL_GENERATIONS} at a time"),
    );

    let permits = Arc::new(tokio::sync::Semaphore::new(MAX_PARALLEL_GENERATIONS));
    let pending = Arc::new(AtomicUsize::new(total));
    let failed = Arc::new(AtomicUsize::new(0));
    for topic in topics {
        let permits = Arc::clone(&permits);
        let pending = Arc::clone(&pending);
        let failed = Arc::clone(&failed);
        let mut lessons = ctx.lessons;
        let s = ctx.settings.read().clone();
        let topic = topic.clone();
        let mut pending_lessons = ctx.pending_lessons;
        spawn(async move {
            // Queued lessons wait here for a free slot; the sidebar row appears once work starts.
            let _permit = permits.acquire().await;
            pending_lessons
                .write()
                .push(display_topic(&topic).to_string());
            match generate_and_save(&s, &topic).await {
                Ok((_, meta)) => lessons.write().push(meta),
                Err(err) => {
                    eprintln!("[teach] '{topic}': {err}");
                    failed.fetch_add(1, Ordering::SeqCst);
                }
            }
            untrack(pending_lessons, display_topic(&topic));
            drop(_permit);
            if pending.fetch_sub(1, Ordering::SeqCst) == 1 {
                generating.set(false);
                let failed = failed.load(Ordering::SeqCst);
                status_message.set(if failed == 0 {
                    "✓ All lessons generated!".to_string()
                } else {
                    format!("⚠ {failed} of {total} lessons failed to generate")
                });
            }
        });
    }
}

/// Curriculum cards hand over a full prompt; the sidebar row shows only the topic.
fn display_topic(topic: &str) -> &str {
    topic
        .strip_prefix("Teach me this topic in depth: ")
        .unwrap_or(topic)
}

fn untrack(mut pending: Signal<Vec<String>>, topic: &str) {
    pending.write().retain(|t| t != topic);
}
