mod ai;
mod components;
mod db;
mod domain_content;
mod domains;
mod export;
mod lesson_parse;
mod markdown;
mod prompts;
mod shell;
mod state;
mod teach;

use components::*;
#[cfg(not(target_os = "android"))]
use dioxus::desktop::Config;
use dioxus::prelude::*;
use state::{Domain, Lesson, LessonMeta, Settings};
use teach::{do_generate_all, do_suggest, do_teach, TeachCtx};

#[cfg(target_os = "android")]
#[no_mangle]
// Exported so dioxus-desktop's mobile glue can dlsym("main") and launch the
// app from the cdylib (dx normally injects this at build time).
fn main() {
    // On Android, window construction and the native menu are meaningless —
    // wry fills the activity view. Custom head still applies (styles + fonts).
    if let Err(e) = db::init_db() {
        eprintln!("[db] init failed: {e}");
    }
    let cfg = dioxus::desktop::Config::new().with_custom_head(shell::custom_head());
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[cfg(not(target_os = "android"))]
fn main() {
    if let Err(e) = db::init_db() {
        eprintln!("[db] init failed: {e}");
    }
    let cfg = Config::new()
        .with_window(shell::window_builder())
        .with_menu(None)
        .with_custom_head(shell::custom_head());
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[component]
fn App() -> Element {
    // Desktop only: write window geometry to disk when it changes.
    #[cfg(not(target_os = "android"))]
    shell::use_window_geometry();

    let initial_settings = ai::with_supported_models(db::get_settings());
    let all_metas = db::get_lesson_metas().unwrap_or_default();
    let initial_metas: Vec<LessonMeta> = all_metas
        .iter()
        .filter(|m| m.domain == initial_settings.domain)
        .cloned()
        .collect();
    let initial_completed = db::get_completed();
    // current_id only applies if it points inside the active domain's library
    let initial_current = db::get_current_id()
        .filter(|id| initial_metas.iter().any(|m| &m.id == id))
        .or_else(|| initial_metas.first().map(|l| l.id.clone()));

    let mut lessons = use_signal(|| initial_metas);
    let mut completed = use_signal(|| initial_completed);
    let mut settings = use_signal(|| initial_settings);
    let mut current_id = use_signal(|| initial_current);
    let mut active_lesson = use_signal(|| current_id.read().as_deref().and_then(db::get_lesson));
    let mut search_query = use_signal(String::new);
    let mut home_open = use_signal(|| false);

    let mut show_playground = use_signal(|| false);
    let mut show_graph = use_signal(|| false);
    let mut show_settings = use_signal(|| false);
    // Active flashcard deck (Some → flashcard viewer replaces main content)
    let mut flash_deck = use_signal(|| None::<Vec<components::flashcards::FlashCard>>);
    // Cards due for spaced review, refreshed on session end / launch
    let mut due_count = use_signal(db::srs::due_count);
    let last_generated = use_signal(|| None::<Lesson>);

    let generating = use_signal(|| false);
    let status_message = use_signal(String::new);
    // Multi-topic plan produced from a single question
    let mut suggestions = use_signal(Vec::<prompts::TopicSuggestion>::new);
    // Topics with a generation in flight; the sidebar shows them as placeholder rows.
    let pending_lessons = use_signal(Vec::<String>::new);
    // Mobile drawers (CSS media queries turn these into off-canvas panels <720px)
    let mut sidebar_open = use_signal(|| false);
    let mut chat_open = use_signal(|| false);

    let teach_ctx = TeachCtx {
        generating,
        status_message,
        settings,
        lessons,
        current_id,
        home_open,
        last_generated,
        active_lesson,
        pending_lessons,
    };

    let handle_prev = Callback::new(move |_| {
        let list = lessons.read().clone();
        let curr = current_id.read().clone();
        if let Some(idx) = curr
            .as_deref()
            .and_then(|id| list.iter().position(|l| l.id == id))
        {
            if idx > 0 {
                current_id.set(Some(list[idx - 1].id.clone()));
                home_open.set(false);
            }
        }
    });

    let handle_next = Callback::new(move |_| {
        let list = lessons.read().clone();
        let curr = current_id.read().clone();
        if let Some(idx) = curr
            .as_deref()
            .and_then(|id| list.iter().position(|l| l.id == id))
        {
            if idx + 1 < list.len() {
                current_id.set(Some(list[idx + 1].id.clone()));
                home_open.set(false);
            }
        }
    });

    // Shared domain switch: persists the choice, reloads that domain's
    // library, and lands the user back on Explore. `chosen` marks the
    // first-launch picker as completed.
    let mut switch_domain = move |d: Domain, chosen: bool| {
        let mut s = settings.read().clone();
        if s.domain == d && s.domain_chosen == chosen {
            return;
        }
        s.domain = d;
        s.domain_chosen = chosen || s.domain_chosen;
        if let Err(e) = db::save_settings(&s) {
            eprintln!("[db] save settings failed: {e}");
        }
        settings.set(s);
        let metas = db::get_lesson_metas_for(d);
        let next_id = metas.first().map(|m| m.id.clone());
        lessons.set(metas);
        completed.set(db::get_completed());
        current_id.set(next_id.clone());
        active_lesson.set(next_id.as_deref().and_then(db::get_lesson));
        suggestions.set(Vec::new());
        search_query.set(String::new());
        home_open.set(true);
    };

    // Apply active reading font to document body
    use_effect(move || {
        let font_val = settings.read().font.clone();
        document::eval(&format!("document.body.dataset.font = '{}';", font_val));
    });

    // Mirror drawer signals onto body classes for the mobile CSS
    use_effect(move || {
        let open = *sidebar_open.read();
        document::eval(&format!(
            "document.body.classList.toggle('sidebar-open', {open});"
        ));
    });
    use_effect(move || {
        let open = *chat_open.read();
        document::eval(&format!(
            "document.body.classList.toggle('chat-open', {open});"
        ));
    });

    // Scrim tap-to-close for the mobile drawers: a click landing outside
    // #sidebar / #chat-panel / .mobile-fabs while a drawer is open closes it.
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                document.addEventListener('click', function(e) {
                    if (!window.matchMedia('(max-width: 720px)').matches) return;
                    var body = document.body;
                    var inSidebar = e.target.closest && e.target.closest('#sidebar');
                    var inChat = e.target.closest && e.target.closest('#chat-panel');
                    var inFab = e.target.closest && e.target.closest('.mobile-fabs');
                    if (body.classList.contains('sidebar-open') && !inSidebar && !inFab) {
                        body.classList.remove('sidebar-open');
                        dioxus.send('closesidebar');
                    } else if (body.classList.contains('chat-open') && !inChat && !inFab) {
                        body.classList.remove('chat-open');
                        dioxus.send('closechat');
                    }
                }, true);
                await new Promise(function() {});
                "#,
            );
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "closesidebar" => sidebar_open.set(false),
                    "closechat" => chat_open.set(false),
                    _ => {}
                }
            }
        });
    });

    // Global keyboard shortcuts: one JS keydown listener piping commands over the eval channel.
    // The trailing `await new Promise(()=>{})` is required: when the eval script resolves,
    // dioxus.close() drops the channel and later dioxus.send() from the listener would be lost.
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                document.addEventListener('keydown', function(e) {
                    var tag = document.activeElement ? document.activeElement.tagName : null;
                    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
                    if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'h' || e.key === 'H')) {
                        e.preventDefault();
                        dioxus.send('home');
                    } else if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'n' || e.key === 'N')) {
                        e.preventDefault();
                        dioxus.send('new');
                    } else if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'f' || e.key === 'F')) {
                        e.preventDefault();
                        dioxus.send('search');
                    } else if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === 'g' || e.key === 'G')) {
                        e.preventDefault();
                        dioxus.send('graph');
                    } else if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && (e.key === 'e' || e.key === 'E')) {
                        e.preventDefault();
                        dioxus.send('chat');
                    } else if (e.key === 'Escape') {
                        e.preventDefault();
                        dioxus.send('esc');
                    } else if (e.altKey && e.key === 'ArrowLeft') {
                        e.preventDefault();
                        dioxus.send('prev');
                    } else if (e.altKey && e.key === 'ArrowRight') {
                        e.preventDefault();
                        dioxus.send('next');
                    } else if (e.ctrlKey && e.key === ',') {
                        e.preventDefault();
                        dioxus.send('settings');
                    }
                });
                await new Promise(function() {});
                "#,
            );
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "home" => home_open.set(true),
                    "new" => {
                        home_open.set(true);
                        // Focus the topic input once the home view has rendered
                        document::eval(
                            r#"(function(){var n=0;var t=setInterval(function(){var el=document.getElementById('topic-input');if(el){el.focus();clearInterval(t);}else if(++n>20){clearInterval(t);}},50);})();"#,
                        );
                    }
                    "esc" => {
                        // Close the topmost surface: drawers first, then modals.
                        if sidebar_open() {
                            sidebar_open.set(false);
                        } else if chat_open() {
                            chat_open.set(false);
                        } else if show_settings() {
                            show_settings.set(false);
                        } else if show_graph() {
                            show_graph.set(false);
                        } else if show_playground() {
                            show_playground.set(false);
                        }
                    }
                    "prev" => handle_prev.call(()),
                    "next" => handle_next.call(()),
                    "search" => {
                        document::eval(
                            r#"(function(){var el=document.getElementById('sidebar-search');if(el){el.focus();el.select();}})();"#,
                        );
                    }
                    "settings" => show_settings.set(true),
                    "graph" => show_graph.set(true),
                    "chat" => chat_open.toggle(),
                    _ => {}
                }
            }
        });
    });

    shell::use_vendor_scripts();

    // Lazily load active lesson from SQLite whenever current_id changes
    use_effect(use_reactive(&current_id, move |id_opt| {
        let id_val = id_opt();
        let l = id_val.as_deref().and_then(db::get_lesson);
        active_lesson.set(l);
        let _ = db::set_current_id(id_val.as_deref());
    }));

    let curr_id_read = current_id.read();
    let active_index = curr_id_read
        .as_deref()
        .and_then(|id| lessons.read().iter().position(|l| l.id == id));

    let has_prev = active_index.map(|idx| idx > 0).unwrap_or(false);
    let has_next = active_index
        .map(|idx| idx + 1 < lessons.read().len())
        .unwrap_or(false);

    let is_curr_completed = curr_id_read
        .as_deref()
        .map(|id| completed.read().iter().any(|c| c == id))
        .unwrap_or(false);

    // Actions
    let handle_toggle_complete = move |_| {
        if let Some(id) = current_id.read().clone() {
            if let Ok(now_done) = db::toggle_completed(&id) {
                let mut comp = completed.write();
                if now_done {
                    if !comp.contains(&id) {
                        comp.push(id);
                    }
                } else {
                    comp.retain(|x| x != &id);
                }
            }
        }
    };

    let handle_delete_by_id = Callback::new(move |id_to_del: String| {
        if let Err(e) = db::delete_lesson(&id_to_del) {
            // The library still has it, so the list must keep it too.
            eprintln!("[db] delete failed: {e}");
            return;
        }
        let mut l_list = lessons.write();
        l_list.retain(|x| x.id != id_to_del);
        completed.write().retain(|x| x != &id_to_del);
        let is_curr = current_id.read().as_ref() == Some(&id_to_del);
        if is_curr {
            let next_id = l_list.first().map(|x| x.id.clone());
            drop(l_list);
            current_id.set(next_id.clone());
            if next_id.is_none() {
                home_open.set(true);
            }
        }
    });

    let handle_delete_current = move |_| {
        if let Some(id) = current_id.read().clone() {
            handle_delete_by_id.call(id);
        }
    };

    let handle_export_markdown = move |_| {
        if let Some(l) = active_lesson.read().clone() {
            let content =
                export::format_markdown_export(&l.title, &l.summary, l.created_at, &l.body);
            let filename = format!("{}.md", export::sanitize_export_filename(&l.title));
            export::download("text/markdown", &filename, &content);
        }
    };

    let handle_export_anki = move |_| {
        if let Some(l) = active_lesson.read().clone() {
            let tsv = export::format_anki_tsv(&l.title, &l.quiz);
            let filename = format!("{}-anki.tsv", export::sanitize_export_filename(&l.title));
            export::download("text/tab-separated-values", &filename, &tsv);
        }
    };
    // First launch: render ONLY the domain picker — chapters stay hidden until chosen.
    if !settings.read().domain_chosen {
        return rsx! {
            DomainPicker {
                on_pick: move |d: Domain| switch_domain(d, true),
            }
        };
    }

    rsx! {
        // Mobile-only floating drawer toggles (hidden on desktop via CSS)
        div {
            class: "mobile-fabs",
            button {
                class: "mobile-fab",
                title: "Library",
                onclick: move |_| {
                    sidebar_open.toggle();
                    chat_open.set(false);
                },
                "☰"
            }
            button {
                class: "mobile-fab",
                title: "AI Tutor",
                onclick: move |_| {
                    chat_open.toggle();
                    sidebar_open.set(false);
                },
                "💬"
            }
        }

        div {
            class: if *chat_open.read() { "layout chat-open" } else { "layout" },
            id: "app-root",

            Sidebar {
                lessons: lessons,
                current_id: current_id,
                completed: completed,
                pending_lessons: pending_lessons,
                search_query: search_query,
                home_open: home_open,
                domain: settings.read().domain,
                chat_open: *chat_open.read(),
                on_toggle_chat: move |_| chat_open.toggle(),
                on_switch_domain: move |d: Domain| switch_domain(d, true),
                on_delete: handle_delete_by_id,
                on_navigated: move |_| {
                    sidebar_open.set(false);
                },
                on_new_topic: move |_| {
                    home_open.set(true);
                    sidebar_open.set(false);
                },
                on_home: move |_| {
                    home_open.set(true);
                    sidebar_open.set(false);
                },
                on_graph: move |_| {
                    show_graph.set(true);
                },
                on_playground: move |_| {
                    show_playground.set(true);
                },
                on_settings: move |_| {
                    show_settings.set(true);
                },
                on_review_due: move |_| {
                    let deck: Vec<components::flashcards::FlashCard> = db::srs::due_cards(50)
                        .into_iter()
                        .map(|c| components::flashcards::FlashCard {
                            card_id: c.card_id,
                            lesson_id: c.lesson_id,
                            lesson_title: c.lesson_title,
                            question: c.question,
                        })
                        .collect();
                    flash_deck.set(Some(deck));
                    // On mobile the drawer covers the whole screen — the review
                    // view opens underneath it unless the drawers close here.
                    sidebar_open.set(false);
                    chat_open.set(false);
                },
                due_count: due_count,
                on_delete_all: move |_| {
                    if let Err(e) = db::delete_all_lessons(settings.read().domain) {
                        // Nothing was deleted, so the library list must stay as it is.
                        eprintln!("[db] delete all failed: {e}");
                        return;
                    }
                    lessons.write().clear();
                    completed.write().clear();
                    current_id.set(None);
                    active_lesson.set(None);
                    home_open.set(true);
                },
            }

            main {
                id: "lesson-view",
                if *home_open.read() || active_lesson.read().is_none() {
                    Explore {
                        lessons: lessons,
                        suggestions: suggestions,
                        domain: settings.read().domain,
                        on_teach: move |t: String| do_teach(&teach_ctx, t),
                        on_suggest: move |q: String| do_suggest(&teach_ctx, suggestions, q),
                        on_generate_all: move |topics: Vec<String>| do_generate_all(&teach_ctx, &topics),
                        on_clear_suggestions: move |_| suggestions.set(Vec::new()),
                        generating: generating,
                        status_message: status_message,
                    }
                } else if let Some(deck) = flash_deck.read().clone() {
                    FlashcardView {
                        deck: deck,
                        on_close: move |_| {
                            flash_deck.set(None);
                            due_count.set(db::srs::due_count());
                        },
                        on_session_end: move |_| {
                            flash_deck.set(None);
                            due_count.set(db::srs::due_count());
                        },
                    }
                } else if let Some(l) = active_lesson.read().clone() {
                    LessonView {
                        lesson: l,
                        is_completed: is_curr_completed,
                        on_toggle_complete: handle_toggle_complete,
                        on_prev: handle_prev,
                        on_next: handle_next,
                        has_prev: has_prev,
                        has_next: has_next,
                        on_delete: handle_delete_current,
                        on_export_markdown: handle_export_markdown,
                        on_export_anki: handle_export_anki,
                        on_flashcards: move |_| {
                            if let Some(l) = active_lesson.read().clone() {
                                let title = l.title.clone();
                                let lid = l.id.clone();
                                let deck: Vec<components::flashcards::FlashCard> = l
                                    .quiz
                                    .iter()
                                    .enumerate()
                                    .map(|(i, q)| components::flashcards::FlashCard {
                                        card_id: format!("{lid}#{i}"),
                                        lesson_id: lid.clone(),
                                        lesson_title: title.clone(),
                                        question: q.clone(),
                                    })
                                    .collect();
                                flash_deck.set(Some(deck));
                            }
                        },
                        on_home: move |_| {
                            home_open.set(true);
                        },
                        on_select_topic: move |topic: String| {
                            do_teach(&teach_ctx, topic);
                        },
                    }
                }
            }

            if *chat_open.read() {
                ChatPanel {
                    lesson: active_lesson.read().clone(),
                    settings: settings,
                    has_any_lessons: !lessons.read().is_empty(),
                    on_close: move |_| chat_open.set(false),
                }
            }
        }

        // Modals
        Bitfield {
            open: show_playground,
            on_close: move |_| show_playground.set(false),
        }

        TopicGraph {
            open: show_graph,
            lessons: lessons,
            completed: completed,
            on_select_lesson: move |id: String| {
                current_id.set(Some(id));
                home_open.set(false);
                show_graph.set(false);
                sidebar_open.set(false);
            },
            on_close: move |_| show_graph.set(false),
        }

        SettingsModal {
            open: show_settings,
            settings: settings,
            lessons: lessons,
            completed: completed,
            on_save: move |new_settings: Settings| {
                if let Err(e) = db::save_settings(&new_settings) {
                    eprintln!("[db] save settings failed: {e}");
                }
                settings.set(new_settings);
                show_settings.set(false);
            },
            on_close: move |_| show_settings.set(false),
        }
    }
}
