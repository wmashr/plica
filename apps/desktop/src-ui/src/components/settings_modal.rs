use crate::i18n::{CUSTOM_CODE, use_i18n};
use crate::icons::*;
use crate::tauri_api::DesktopSettings;
use crate::tool_registry::HomePrefs;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Viewer,
    Privacy,
}

#[component]
pub fn SettingsModal(
    desktop_settings: ReadSignal<DesktopSettings>,
    home_prefs: ReadSignal<HomePrefs>,
    theme_mode: ReadSignal<String>,
    auto_check_updates: ReadSignal<bool>,
    is_default_pdf_app: ReadSignal<bool>,
    on_save_desktop_settings: Callback<DesktopSettings>,
    on_update_home_prefs: Callback<HomePrefs>,
    on_set_theme_mode: Callback<String>,
    on_set_auto_update: Callback<bool>,
    on_check_updates: Callback<()>,
    on_set_default_app: Callback<()>,
    on_open_browser_guide: Callback<()>,
    on_load_lang_file: Callback<()>,
    on_reset_home: Callback<()>,
    on_clear_recent: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let (active_tab, set_active_tab) = signal(SettingsTab::General);

    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div
                class="modal settings-modal"
                role="dialog"
                aria-modal="true"
                aria-label=move || i18n.t("settings.title", "Settings")
                on:click=move |ev: leptos::ev::MouseEvent| ev.stop_propagation()
            >
                <div class="modal-header">
                    <div style="display:flex;align-items:center;gap:8px">
                        {svg_icon(IC_SETTINGS, 17, "currentColor")}
                        <h3 style="margin:0">{move || i18n.t("settings.title", "Settings")}</h3>
                    </div>
                    <button
                        type="button"
                        class="mini-btn"
                        aria-label=move || i18n.t("common.close", "Close")
                        on:click=move |_| on_close.run(())
                    >
                        {svg_icon(IC_X, 16, "currentColor")}
                    </button>
                </div>

                <div class="settings-layout">
                    <nav class="settings-tabs" role="tablist">
                        {[
                            (SettingsTab::General, "settings.tab.general", "General"),
                            (SettingsTab::Appearance, "settings.tab.appearance", "Appearance & Home"),
                            (SettingsTab::Viewer, "settings.tab.viewer", "Viewer & Print"),
                            (SettingsTab::Privacy, "settings.tab.privacy", "Updates & Privacy"),
                        ]
                        .into_iter()
                        .map(|(tab, key, fallback)| {
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected=move || if active_tab.get() == tab { "true" } else { "false" }
                                    class=move || if active_tab.get() == tab { "settings-tab active" } else { "settings-tab" }
                                    on:click=move |_| set_active_tab.set(tab)
                                >
                                    {move || i18n.t(key, fallback)}
                                </button>
                            }
                        })
                        .collect_view()}
                    </nav>

                    <div class="settings-body">
                        {move || match active_tab.get() {
                            SettingsTab::General => view! {
                                <div class="settings-section">
                                    <label class="settings-check-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || desktop_settings.get().show_tray_icon
                                            on:change=move |ev| {
                                                let checked = event_target_checked(&ev);
                                                let mut next = desktop_settings.get_untracked();
                                                next.show_tray_icon = checked;
                                                if !checked {
                                                    next.close_to_tray = false;
                                                }
                                                on_save_desktop_settings.run(next);
                                            }
                                        />
                                        <div>
                                            <strong>{move || if crate::i18n::is_mac() {
                                                i18n.t("settings.show_menu_bar", "Show icon in the menu bar")
                                            } else {
                                                i18n.t("settings.show_tray", "Show system tray icon")
                                            }}</strong>
                                            <span class="settings-hint">
                                                {move || if crate::i18n::is_mac() {
                                                    i18n.t("settings.show_menu_bar_hint", "Keep quick actions at the top of the screen.")
                                                } else {
                                                    i18n.t("settings.show_tray_hint", "Keep quick actions in the notification area. Turning this off also disables close-to-tray.")
                                                }}
                                            </span>
                                        </div>
                                    </label>

                                    <label class="settings-check-row settings-tray-only">
                                        <input
                                            type="checkbox"
                                            disabled=move || !desktop_settings.get().show_tray_icon
                                            prop:checked=move || desktop_settings.get().close_to_tray
                                            on:change=move |ev| {
                                                let mut next = desktop_settings.get_untracked();
                                                next.close_to_tray = event_target_checked(&ev);
                                                on_save_desktop_settings.run(next);
                                            }
                                        />
                                        <div>
                                            <strong>{move || i18n.t("settings.close_to_tray", "Close to system tray")}</strong>
                                            <span class="settings-hint">
                                                {move || i18n.t("settings.close_to_tray_hint", "Hide the window to the tray when clicking X on Windows instead of quitting FolioWing.")}
                                            </span>
                                        </div>
                                    </label>

                                    <label class="settings-check-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || desktop_settings.get().word_external_engine
                                            on:change=move |ev| {
                                                let mut next = desktop_settings.get_untracked();
                                                next.word_external_engine = event_target_checked(&ev);
                                                on_save_desktop_settings.run(next);
                                            }
                                        />
                                        <div>
                                            <strong>{move || i18n.t("settings.word_external_engine", "Use installed LibreOffice / Word for exact Word to PDF layout")}</strong>
                                            <span class="settings-hint">
                                                {move || i18n.t("settings.word_external_engine_hint", "Off by default. When on, the Word to PDF tool uses your installed LibreOffice or Microsoft Word if found, and tells you which engine ran. Otherwise the built-in converter is used.")}
                                            </span>
                                        </div>
                                    </label>

                                    <label class="settings-check-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || home_prefs.get().restore_session
                                            on:change=move |ev| {
                                                let mut next = home_prefs.get_untracked();
                                                next.restore_session = event_target_checked(&ev);
                                                on_update_home_prefs.run(next);
                                            }
                                        />
                                        <div>
                                            <strong>{move || i18n.t("settings.restore_session", "Offer to restore previous session")}</strong>
                                            <span class="settings-hint">
                                                {move || i18n.t("settings.restore_session_hint", "Show the recovery banner on startup if documents were left open.")}
                                            </span>
                                        </div>
                                    </label>

                                    <div class="settings-card">
                                        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap">
                                            <strong>{move || i18n.t("home.default_app.title", "Default PDF App")}</strong>
                                            <Show when=move || is_default_pdf_app.get()>
                                                <span class="sig-badge ok">{move || i18n.t("home.default_app.active", "Active")}</span>
                                            </Show>
                                        </div>
                                        <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:8px">
                                            <button type="button" class="btn btn-sm btn-primary" on:click=move |_| on_set_default_app.run(())>
                                                {move || i18n.t("home.default_app.btn", "Set as Default PDF App")}
                                            </button>
                                            <button type="button" class="btn btn-sm" on:click=move |_| on_open_browser_guide.run(())>
                                                {move || i18n.t("home.browser_pdfs.btn", "Setup guide")}
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            }.into_any(),
                            SettingsTab::Appearance => view! {
                                <div class="settings-section">
                                    <div class="settings-row">
                                        <label for="settings-theme-select">
                                            {move || i18n.t("settings.theme", "Theme")}
                                        </label>
                                        <select
                                            id="settings-theme-select"
                                            class="select"
                                            prop:value=move || theme_mode.get()
                                            on:change=move |ev| on_set_theme_mode.run(event_target_value(&ev))
                                        >
                                            <option value="system">{move || i18n.t("settings.theme_system", "System default")}</option>
                                            <option value="dark">{move || i18n.t("settings.theme_dark", "Dark")}</option>
                                            <option value="light">{move || i18n.t("settings.theme_light", "Light")}</option>
                                        </select>
                                    </div>

                                    <div class="settings-row">
                                        <label for="settings-lang-select">
                                            {move || i18n.t("lang.label", "Language")}
                                        </label>
                                        <div style="display:flex;gap:6px;flex-wrap:wrap">
                                            <select
                                                id="settings-lang-select"
                                                class="select"
                                                style="flex:1;min-width:150px"
                                                on:change=move |ev| {
                                                    let val = event_target_value(&ev);
                                                    if val == "__load__" {
                                                        on_load_lang_file.run(());
                                                    } else {
                                                        i18n.set_locale(val);
                                                    }
                                                }
                                            >
                                                {move || {
                                                    let cur = i18n.code.get();
                                                    let list = i18n.locales.get();
                                                    list.into_iter().map(|m| {
                                                        let code = m.code.clone();
                                                        let display = if m.code == CUSTOM_CODE {
                                                            format!("* {}", m.native)
                                                        } else {
                                                            format!("{} · {}", m.code.to_ascii_uppercase(), m.native)
                                                        };
                                                        let is_sel = cur == code;
                                                        view! { <option value=code selected=is_sel>{display}</option> }
                                                    }).collect_view()
                                                }}
                                            </select>
                                            <button type="button" class="btn btn-sm" on:click=move |_| on_load_lang_file.run(())>
                                                {move || i18n.t("lang.load_file", "Load language file (.json)…")}
                                            </button>
                                        </div>
                                    </div>

                                    <div class="settings-card">
                                        <strong style="display:block;margin-bottom:8px">
                                            {move || i18n.t("settings.home_sections", "Home screen sections")}
                                        </strong>
                                        <div class="settings-checks-grid">
                                            <label class="settings-inline-check">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || home_prefs.get().show_hero
                                                    on:change=move |ev| {
                                                        let mut p = home_prefs.get_untracked();
                                                        p.show_hero = event_target_checked(&ev);
                                                        on_update_home_prefs.run(p);
                                                    }
                                                />
                                                <span>{move || i18n.t("settings.home_hero", "Welcome banner")}</span>
                                            </label>
                                            <label class="settings-inline-check">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || home_prefs.get().show_tools
                                                    on:change=move |ev| {
                                                        let mut p = home_prefs.get_untracked();
                                                        p.show_tools = event_target_checked(&ev);
                                                        on_update_home_prefs.run(p);
                                                    }
                                                />
                                                <span>{move || i18n.t("settings.home_tools", "Pinned / Suggested tools")}</span>
                                            </label>
                                            <label class="settings-inline-check">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || home_prefs.get().show_templates
                                                    on:change=move |ev| {
                                                        let mut p = home_prefs.get_untracked();
                                                        p.show_templates = event_target_checked(&ev);
                                                        on_update_home_prefs.run(p);
                                                    }
                                                />
                                                <span>{move || i18n.t("settings.home_templates", "Templates")}</span>
                                            </label>
                                            <label class="settings-inline-check">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || home_prefs.get().show_for_you
                                                    on:change=move |ev| {
                                                        let mut p = home_prefs.get_untracked();
                                                        p.show_for_you = event_target_checked(&ev);
                                                        on_update_home_prefs.run(p);
                                                    }
                                                />
                                                <span>{move || i18n.t("settings.home_for_you", "For you")}</span>
                                            </label>
                                        </div>
                                        <div class="settings-row" style="margin-top:10px">
                                            <label for="settings-recent-view">
                                                {move || i18n.t("settings.recent_layout", "Recent files layout")}
                                            </label>
                                            <select
                                                id="settings-recent-view"
                                                class="select"
                                                prop:value=move || home_prefs.get().recent_view
                                                on:change=move |ev| {
                                                    let mut p = home_prefs.get_untracked();
                                                    p.recent_view = event_target_value(&ev);
                                                    on_update_home_prefs.run(p);
                                                }
                                            >
                                                <option value="list">{move || i18n.t("home.list_view", "List view")}</option>
                                                <option value="grid">{move || i18n.t("home.grid_view", "Grid view")}</option>
                                            </select>
                                        </div>
                                        <div style="margin-top:10px">
                                            <button type="button" class="btn btn-sm" on:click=move |_| on_reset_home.run(())>
                                                {move || i18n.t("settings.reset_home", "Reset Home & pinned tools")}
                                            </button>
                                        </div>
                                    </div>
                                </div>
                            }.into_any(),
                            SettingsTab::Viewer => view! {
                                <div class="settings-section">
                                    <label class="settings-check-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || home_prefs.get().show_bottom_bar
                                            on:change=move |ev| {
                                                let mut p = home_prefs.get_untracked();
                                                p.show_bottom_bar = event_target_checked(&ev);
                                                on_update_home_prefs.run(p);
                                            }
                                        />
                                        <div>
                                            <strong>{move || i18n.t("settings.show_bottom_bar", "Show bottom quick bar")}</strong>
                                            <span class="settings-hint">
                                                {move || i18n.t("settings.show_bottom_bar_hint", "Quick-action bar at the bottom of the document view (Quick summary, Edit PDF, Add stamp, Organize, Compare). Its actions stay available from the toolbar and side panels when hidden.")}
                                            </span>
                                        </div>
                                    </label>

                                    <div class="settings-row">
                                        <label for="settings-zoom-select">
                                            {move || i18n.t("settings.default_zoom", "Default zoom")}
                                        </label>
                                        <select
                                            id="settings-zoom-select"
                                            class="select"
                                            prop:value=move || home_prefs.get().default_zoom_mode
                                            on:change=move |ev| {
                                                let mut p = home_prefs.get_untracked();
                                                p.default_zoom_mode = event_target_value(&ev);
                                                on_update_home_prefs.run(p);
                                            }
                                        >
                                            <option value="fit_width">{move || i18n.t("settings.zoom_fit_width", "Fit width")}</option>
                                            <option value="fit_page">{move || i18n.t("settings.zoom_fit_page", "Fit page")}</option>
                                            <option value="actual">{move || i18n.t("settings.zoom_actual", "100% actual size")}</option>
                                        </select>
                                    </div>

                                    <div class="settings-row">
                                        <label for="settings-print-dpi">
                                            {move || i18n.t("settings.print_dpi", "Default print quality")}
                                        </label>
                                        <select
                                            id="settings-print-dpi"
                                            class="select"
                                            prop:value=move || home_prefs.get().default_print_dpi.to_string()
                                            on:change=move |ev| {
                                                if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                                    let mut p = home_prefs.get_untracked();
                                                    p.default_print_dpi = v;
                                                    on_update_home_prefs.run(p);
                                                }
                                            }
                                        >
                                            <option value="200">{move || i18n.t("print.quality_standard", "Standard (200 DPI)")}</option>
                                            <option value="300">{move || i18n.t("print.quality_high", "High (300 DPI)")}</option>
                                            <option value="400">{move || i18n.t("print.quality_ultra", "Ultra (400 DPI)")}</option>
                                            <option value="600">{move || i18n.t("print.quality_maximum", "Maximum (600 DPI)")}</option>
                                        </select>
                                    </div>

                                    <div class="settings-row">
                                        <label for="settings-print-margin">
                                            {move || i18n.t("settings.print_margins", "Default print margins")}
                                        </label>
                                        <select
                                            id="settings-print-margin"
                                            class="select"
                                            prop:value=move || home_prefs.get().default_print_margin_mm.to_string()
                                            on:change=move |ev| {
                                                if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                                    let mut p = home_prefs.get_untracked();
                                                    p.default_print_margin_mm = v;
                                                    on_update_home_prefs.run(p);
                                                }
                                            }
                                        >
                                            <option value="0">{move || i18n.t("print.margin_none", "None (0 mm)")}</option>
                                            <option value="6">{move || i18n.t("print.margin_narrow", "Narrow (6 mm)")}</option>
                                            <option value="12">{move || i18n.t("print.margin_default", "Default (12 mm)")}</option>
                                        </select>
                                    </div>
                                </div>
                            }.into_any(),
                            SettingsTab::Privacy => view! {
                                <div class="settings-section">
                                    <label class="settings-check-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || auto_check_updates.get()
                                            on:change=move |ev| on_set_auto_update.run(event_target_checked(&ev))
                                        />
                                        <div>
                                            <strong>{move || i18n.t("updates.auto_opt_in", "Check GitHub Releases on startup (off by default)")}</strong>
                                            <span class="settings-hint">
                                                {move || i18n.t("settings.offline_note", "FolioWing works completely offline with no accounts, analytics, or background telemetry. Update checks only contact github.com/wmashr/FolioWing when enabled.")}
                                            </span>
                                        </div>
                                    </label>
                                    <details style="padding:12px">
                                        <summary>"Credits and MIT license"</summary>
                                        <p>"FolioWing by wmashr · Based on Paperbat by Vijay Brara (TargetZero1) and contributors."</p>
                                        <pre style="white-space:pre-wrap;font:inherit">{include_str!("../../../../../LICENSE")}</pre>
                                    </details>

                                    <div style="display:flex;gap:8px;flex-wrap:wrap">
                                        <button type="button" class="btn btn-sm btn-primary" on:click=move |_| {
                                            on_close.run(());
                                            on_check_updates.run(());
                                        }>
                                            {move || i18n.t("updates.recheck", "Check Again")}
                                        </button>
                                        <button type="button" class="btn btn-sm" on:click=move |_| on_clear_recent.run(())>
                                            {svg_icon(IC_TRASH, 13, "currentColor")}
                                            <span>{move || i18n.t("home.clear_recent", "Clear recent")}</span>
                                        </button>
                                    </div>
                                </div>
                            }.into_any(),
                        }}
                    </div>
                </div>

                <div class="modal-actions">
                    <button type="button" class="btn btn-primary" on:click=move |_| on_close.run(())>
                        {move || i18n.t("common.close", "Close")}
                    </button>
                </div>
            </div>
        </div>
    }
}
