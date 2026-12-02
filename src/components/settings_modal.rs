use crate::components::Dialog;
use crate::state::{LessonMeta, Settings};
use dioxus::prelude::*;

// Revert live font preview so a changed-but-unsaved font doesn't leak past close.
fn close_dialog(saved_font: &str, mut open: Signal<bool>, on_close: Option<EventHandler<()>>) {
    let _ = document::eval(&format!("document.body.dataset.font = {:?};", saved_font));
    open.set(false);
    if let Some(h) = &on_close {
        h.call(());
    }
}

#[component]
pub fn SettingsModal(
    open: Signal<bool>,
    settings: Signal<Settings>,
    lessons: Signal<Vec<LessonMeta>>,
    completed: Signal<Vec<String>>,
    #[props(default)] on_save: Option<EventHandler<Settings>>,
    #[props(default)] on_close: Option<EventHandler<()>>,
) -> Element {
    let initial = settings.read().clone();
    let mut provider = use_signal(|| initial.provider.clone());
    let mut base_url = use_signal(|| initial.base_url.clone());
    let mut api_key = use_signal(|| initial.api_key.clone());
    let mut model = use_signal(|| initial.model.clone());
    let mut ag_model = use_signal(|| initial.ag_model.clone());
    let mut gcp_project = use_signal(|| initial.gcp_project.clone());
    let mut font = use_signal(|| initial.font.clone());

    let mut delete_all_armed = use_signal(|| false);
    let mut ag_status_text = use_signal(|| "Checking…".to_string());
    let mut ag_logged_in = use_signal(|| false);
    let mut ag_is_omp = use_signal(|| false);
    let mut ag_models_list = use_signal(crate::ai::antigravity_models);
    let mut test_result = use_signal(|| (String::new(), false));

    // Refresh Ag status whenever the modal opens
    use_effect(use_reactive(&*open.read(), move |is_open| {
        if is_open {
            delete_all_armed.set(false);
            spawn(async move {
                let st = crate::ai::antigravity_status().await;
                if st.logged_in && st.source == "omp" {
                    ag_status_text.set(format!(
                        "✓ Antigravity via omp — {} · no login needed",
                        st.email
                    ));
                    ag_logged_in.set(true);
                    ag_is_omp.set(true);
                } else if st.logged_in {
                    ag_status_text.set(format!("✓ {} · project {}", st.email, st.project_id));
                    ag_logged_in.set(true);
                    ag_is_omp.set(false);
                } else {
                    ag_status_text.set("Not logged in".to_string());
                    ag_logged_in.set(false);
                    ag_is_omp.set(false);
                }
                ag_models_list.set(crate::ai::antigravity_models());
            });
        }
    }));

    if !*open.read() {
        return rsx! {};
    }
    let test_connection = move |_| {
        test_result.set(("Testing connection…".to_string(), false));
        let prov = provider.read().clone();
        let ag_m = ag_model.read().clone();
        let base_u = base_url.read().clone();
        let key = api_key.read().clone();
        let oai_m = model.read().clone();

        spawn(async move {
            let msg = vec![crate::ai::AgChatMsg {
                role: "user".to_string(),
                content: "Reply with the single word: ok".to_string(),
            }];
            let res = if crate::ai::provider_def(&prov).map(|d| d.kind)
                == Some(crate::ai::ProviderKind::Antigravity)
            {
                crate::ai::antigravity_chat(&ag_m, &msg, Some(50), Some(15), None).await
            } else {
                crate::ai::ai_chat(&base_u, &key, &oai_m, &msg).await
            };
            match res {
                Ok(reply) => {
                    let clean = reply.trim();
                    let short: String = clean.chars().take(40).collect();
                    test_result.set((format!("✓ {}", short), true));
                }
                Err(e) => {
                    let clean = e.trim();
                    let short: String = clean.chars().take(80).collect();
                    test_result.set((format!("✗ {}", short), false));
                }
            }
        });
    };

    let import_status = use_signal(String::new);
    let import_json = move |_| {
        let mut status = import_status;
        spawn(async move {
            // Read the picked file in JS, then upsert it into the library.
            let mut eval = document::eval(
                r#"
                const inp = document.getElementById('import-file-input');
                inp.value = '';
                inp.onchange = function() {
                    const f = inp.files[0];
                    if (f) f.text().then(t => dioxus.send(t));
                };
                inp.click();
                await new Promise(function() {});
                "#,
            );
            match eval.recv::<String>().await {
                Ok(text) => match crate::db::import_lessons_json(&text) {
                    Ok(n) => {
                        let metas = crate::db::get_lesson_metas().unwrap_or_default();
                        lessons.set(metas.clone());
                        let done = crate::db::get_completed();
                        completed.set(done);
                        status.set(format!("✓ Imported {n} lessons"));
                    }
                    Err(e) => status.set(format!("✗ {e}")),
                },
                Err(_) => status.set("✗ Import cancelled".to_string()),
            }
        });
    };

    let export_json = move |_| match crate::db::export_all_json() {
        Ok(json_str) => {
            crate::export::download(
                "application/json;charset=utf-8",
                "learner-library.json",
                &json_str,
            );
            test_result.set(("✓ Library backup exported".to_string(), true));
        }
        Err(_) => {
            test_result.set(("No lessons to export".to_string(), false));
        }
    };

    let reset_progress = move |_| {
        if let Err(e) = crate::db::clear_progress() {
            test_result.set((format!("✗ Could not reset progress: {e}"), false));
            return;
        }
        completed.write().clear();
        test_result.set(("✓ Progress reset to 0".to_string(), true));
    };

    let prov_def = crate::ai::provider_def(&provider.read());
    let is_antigravity = prov_def.map(|d| d.kind) == Some(crate::ai::ProviderKind::Antigravity);
    let (test_text, test_pass) = test_result.read().clone();

    rsx! {
        Dialog {
            id: "settings-dialog",
            style: "max-height: 90vh; overflow-y: auto;",
            on_close: move |_| close_dialog(&settings.read().font, open, on_close),
            form {
                class: "settings-form",
                onsubmit: move |e| {
                    e.prevent_default();
                    let new_settings = Settings {
                        provider: provider.read().clone(),
                        base_url: base_url.read().trim().to_string(),
                        api_key: api_key.read().trim().to_string(),
                        model: model.read().trim().to_string(),
                        ag_model: ag_model.read().clone(),
                        gcp_project: gcp_project.read().trim().to_string(),
                        font: font.read().clone(),
                        speed_migrated: Some(true),
                        domain: settings.read().domain,
                        domain_chosen: settings.read().domain_chosen,
                    };
                    settings.set(new_settings.clone());
                    let _ = document::eval(&format!("document.body.dataset.font = {:?};", new_settings.font));
                    close_dialog(&new_settings.font, open, on_close);
                    if let Some(handler) = &on_save {
                        handler.call(new_settings);
                    }
                },
                div {
                    style: "display: flex; align-items: center; justify-content: space-between;",
                    h3 { "AI Settings" }
                    button {
                        r#type: "button",
                        class: "ghost",
                        style: "padding: 2px 8px;",
                        onclick: move |_| close_dialog(&settings.read().font, open, on_close),
                        "✕"
                    }
                }

                label {
                    "Provider"
                    select {
                        id: "set-provider",
                        value: "{provider.read()}",
                        onchange: move |e| {
                            let v = e.value();
                            if let Some(def) = crate::ai::provider_def(&v) {
                                if !def.default_base_url.is_empty() {
                                    base_url.set(def.default_base_url.to_string());
                                }
                                let unset = {
                                    let m = model.read();
                                    m.trim().is_empty() || m.as_str() == "gemini-3-flash"
                                };
                                if unset {
                                    // gemini-3-flash is retired; migrate stored defaults.
                                    model.set(def.default_model.to_string());
                                }
                            }
                            provider.set(v);
                        },
                        for p in crate::ai::PROVIDERS {
                            option {
                                value: "{p.id}",
                                "{p.label}"
                            }
                        }
                    }
                }

                if is_antigravity {
                    div {
                        id: "antigravity-panel",
                        p {
                            class: "hint",
                            "Signs in with your Google account through the same OAuth flow omp uses for its Gemini CLI provider (Cloud Code Assist). A browser window opens; sign in and return here. Personal Google accounts work out of the box."
                        }
                        div {
                            class: "settings-actions",
                            style: "margin: 8px 0;",
                            span {
                                id: "ag-status",
                                style: if *ag_logged_in.read() { "color: var(--success);" } else { "color: var(--muted);" },
                                "{ag_status_text.read()}"
                            }
                            span { class: "spacer" }
                            if *ag_logged_in.read() && !*ag_is_omp.read() {
                                button {
                                    r#type: "button",
                                    id: "btn-ag-logout",
                                    class: "ghost",
                                    onclick: move |_| {
                                        spawn(async move {
                                            let _ = crate::ai::antigravity_logout().await;
                                            ag_status_text.set("Not logged in".to_string());
                                            ag_logged_in.set(false);
                                            ag_is_omp.set(false);
                                        });
                                    },
                                    "Logout"
                                }
                            }
                            if !*ag_logged_in.read() {
                                button {
                                    r#type: "button",
                                    id: "btn-ag-login",
                                    onclick: move |_| {
                                        let gcp = gcp_project.read().trim().to_string();
                                        let gcp_opt = if gcp.is_empty() { None } else { Some(gcp) };
                                        ag_status_text.set("Waiting for browser sign-in…".to_string());
                                        spawn(async move {
                                            match crate::ai::antigravity_login(gcp_opt).await {
                                                Ok(info) => {
                                                    let email = info["email"].as_str().unwrap_or("");
                                                    let proj = info["projectId"].as_str().unwrap_or("");
                                                    ag_status_text.set(format!("✓ {} · project {}", email, proj));
                                                    ag_logged_in.set(true);
                                                    ag_is_omp.set(false);
                                                }
                                                Err(e) => {
                                                    ag_status_text.set(format!("login failed: {}", e));
                                                }
                                            }
                                        });
                                    },
                                    "Login with Google"
                                }
                            }
                        }
                        if !*ag_is_omp.read() {
                            label {
                                "GCP project ID "
                                span { class: "hint-inline", "(only for standard-tier / workspace accounts)" }
                                input {
                                    id: "set-gcp",
                                    r#type: "text",
                                    placeholder: "leave empty for personal accounts",
                                    value: "{gcp_project.read()}",
                                    oninput: move |e| gcp_project.set(e.value()),
                                }
                            }
                        }
                        label {
                            "Model"
                            select {
                                id: "set-ag-model",
                                value: "{ag_model.read()}",
                                onchange: move |e| ag_model.set(e.value()),
                                for m in ag_models_list.read().iter() {
                                    option {
                                        value: "{m}",
                                        "{m}"
                                    }
                                }
                            }
                        }
                    }
                } else if let Some(def) = prov_def {
                    div {
                        id: "{def.id}-panel",
                        p {
                            class: "hint",
                            "{def.hint.0}"
                            strong { "{def.hint.1}" }
                            "{def.hint.2}"
                        }
                        if def.default_base_url.is_empty() {
                            label {
                                "Base URL"
                                input {
                                    id: "set-url",
                                    r#type: "text",
                                    placeholder: "{def.url_placeholder}",
                                    value: "{base_url.read()}",
                                    oninput: move |e| base_url.set(e.value()),
                                }
                            }
                        }
                        if !def.key_placeholder.is_empty() {
                            label {
                                "API key "
                                span { class: "hint-inline", "{def.key_hint}" }
                                input {
                                    id: "set-key",
                                    r#type: "password",
                                    placeholder: "{def.key_placeholder}",
                                    value: "{api_key.read()}",
                                    oninput: move |e| api_key.set(e.value()),
                                }
                            }
                        }
                        label {
                            "Model"
                            if def.models.is_empty() {
                                input {
                                    id: "set-model",
                                    r#type: "text",
                                    placeholder: "{def.default_model}",
                                    value: "{model.read()}",
                                    oninput: move |e| model.set(e.value()),
                                }
                            } else {
                                select {
                                    id: "set-model",
                                    value: "{model.read()}",
                                    onchange: move |e| model.set(e.value()),
                                    for m in def.models {
                                        option { value: "{m}", "{m}" }
                                    }
                                    if !def.models.contains(&model.read().as_str()) {
                                        option { value: "{model.read()}", "{model.read()}" }
                                    }
                                }
                            }
                        }
                    }
                }

                label {
                    "Reading Font"
                    select {
                        id: "set-font",
                        value: "{font.read()}",
                        onchange: move |e| {
                            let f = e.value();
                            font.set(f.clone());
                            let _ = document::eval(&format!("document.body.dataset.font = {:?};", f));
                        },
                        option { value: "inter", "Inter (Modern & Crisp Screen Sans)" }
                        option { value: "atkinson", "Atkinson Hyperlegible (Maximum Legibility)" }
                        option { value: "system", "System / Adwaita Sans (Native Desktop)" }
                        option { value: "serif", "Charter / Serif (Classic Technical Book)" }
                    }
                }

                div {
                    class: "settings-actions",
                    button {
                        r#type: "button",
                        id: "btn-test",
                        class: "ghost",
                        onclick: test_connection,
                        "Test connection"
                    }
                    if !test_text.is_empty() {
                        span {
                            id: "test-result",
                            class: if test_pass { "pass" } else { "" },
                            "{test_text}"
                        }
                    }
                    span { class: "spacer" }
                    button {
                        r#type: "button",
                        id: "btn-import-json",
                        class: "ghost",
                        onclick: import_json,
                        "Import Library (JSON)"
                    }
                    input {
                        r#type: "file",
                        id: "import-file-input",
                        accept: ".json,application/json",
                        style: "display:none",
                    }
                    if !import_status.is_empty() {
                        span {
                            id: "import-result",
                            class: if import_status().starts_with('✓') { "pass" } else { "" },
                            "{import_status}"
                        }
                    }
                    button {
                        r#type: "button",
                        id: "btn-export-json",
                        class: "ghost",
                        onclick: export_json,
                        "Export Library (JSON)"
                    }
                    button {
                        r#type: "submit",
                        id: "btn-save",
                        "Save"
                    }
                }

                div {
                    class: "settings-actions danger-zone",
                    button {
                        r#type: "button",
                        id: "btn-reset-progress",
                        class: "ghost danger",
                        onclick: reset_progress,
                        "Reset progress"
                    }
                    button {
                        r#type: "button",
                        id: "btn-settings-delete-all",
                        class: "ghost danger",
                        onclick: move |_| {
                            if *delete_all_armed.read() {
                                delete_all_armed.set(false);
                                match crate::db::delete_all_lessons(settings.read().domain) {
                                    Ok(()) => {
                                        lessons.write().clear();
                                        completed.write().clear();
                                    }
                                    Err(e) => test_result.set((format!("✗ Could not delete lessons: {e}"), false)),
                                }
                            } else {
                                delete_all_armed.set(true);
                            }
                        },
                        if *delete_all_armed.read() {
                            "Sure? Delete all lessons"
                        } else {
                            "Delete all lessons"
                        }
                    }
                }
            }
        }
    }
}
