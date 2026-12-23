use std::collections::BTreeMap;

use ely_core::layout::Scrollbar;
use gpui::{Asset, Axis, ListAlignment, ListState, RenderOnce, list};

use super::*;
use crate::defaults::{
    self, Application, Catalog, Support, Target,
    environment::{Variable, variables},
};

struct Group {
    name: &'static str,
    icon: IconName,
    description: &'static str,
    types: &'static [&'static str],
}

const GROUPS: &[Group] = &[
    Group {
        name: "Web browser",
        icon: IconName::Globe,
        description: "HTTP, HTTPS, HTML and XHTML",
        types: &[
            "x-scheme-handler/http",
            "x-scheme-handler/https",
            "text/html",
            "application/xhtml+xml",
        ],
    },
    Group {
        name: "File manager",
        icon: IconName::FolderOpen,
        description: "Folders",
        types: &["inode/directory"],
    },
    Group {
        name: "Terminal",
        icon: IconName::Terminal,
        description: "XDG terminal emulator",
        types: &[],
    },
    Group {
        name: "Email",
        icon: IconName::Mail,
        description: "Mail links",
        types: &["x-scheme-handler/mailto"],
    },
    Group {
        name: "Calendar",
        icon: IconName::Calendar,
        description: "Calendar files and webcal links",
        types: &["text/calendar", "x-scheme-handler/webcal"],
    },
    Group {
        name: "Text editor",
        icon: IconName::NotebookPen,
        description: "Plain text",
        types: &["text/plain"],
    },
    Group {
        name: "PDF viewer",
        icon: IconName::FileText,
        description: "PDF documents",
        types: &["application/pdf"],
    },
    Group {
        name: "Image viewer",
        icon: IconName::Image,
        description: "JPEG, PNG, GIF, WebP and AVIF",
        types: &[
            "image/jpeg",
            "image/png",
            "image/gif",
            "image/webp",
            "image/avif",
        ],
    },
    Group {
        name: "Music player",
        icon: IconName::Music,
        description: "MP3, FLAC, Ogg and WAV",
        types: &["audio/mpeg", "audio/flac", "audio/ogg", "audio/x-wav"],
    },
    Group {
        name: "Video player",
        icon: IconName::Video,
        description: "MP4, WebM, MKV and AVI",
        types: &[
            "video/mp4",
            "video/webm",
            "video/x-matroska",
            "video/x-msvideo",
        ],
    },
    Group {
        name: "Archive manager",
        icon: IconName::Archive,
        description: "ZIP, TAR and 7z",
        types: &[
            "application/zip",
            "application/x-tar",
            "application/x-7z-compressed",
        ],
    },
];

fn type_label(mime: &str) -> String {
    if mime == "inode/directory" {
        return "folders".to_owned();
    }
    mime.strip_prefix("x-scheme-handler/").map_or_else(
        || mime.to_owned(),
        |scheme| format!("{} links", scheme.to_ascii_uppercase()),
    )
}

fn environment_note(keys: &[&str]) -> Option<String> {
    let commands = keys
        .iter()
        .filter_map(|key| {
            let value = std::env::var(key).ok()?;
            let command = value.split_whitespace().next()?;
            Some(format!("${key} ({command})"))
        })
        .collect::<Vec<_>>();
    (!commands.is_empty()).then(|| {
        format!(
            "Some programs use {} from this session instead.",
            commands.join(" or ")
        )
    })
}

fn scan() -> Catalog {
    Catalog::load(GROUPS.iter().flat_map(|group| group.types.iter().copied()))
}

#[derive(Clone)]
struct Selection {
    name: String,
    target: Target,
}

impl Group {
    fn target(&self) -> Target {
        if self.types.is_empty() {
            Target::Terminal
        } else {
            Target::Types(self.types.iter().map(|mime| mime.to_string()).collect())
        }
    }
}

// Store lightweight row references. Widgets and icon requests are created only
// when GPUI lays out the viewport and a small margin on either side.
#[derive(Clone, Copy)]
enum Row {
    Group(&'static Group),
    Type(usize),
    Details,
    Heading(&'static str),
    App(usize, bool),
    Empty(&'static str),
}

struct Results {
    rows: Vec<Row>,
    state: ListState,
}

impl Results {
    fn new(rows: Vec<Row>) -> Self {
        Self {
            state: ListState::new(rows.len(), ListAlignment::Top, px(180.)),
            rows,
        }
    }

    fn overview(types: &[String], query: &str) -> Self {
        let mut rows = Vec::new();
        for group in GROUPS {
            if query.is_empty()
                || group.name.to_lowercase().contains(query)
                || group.description.to_lowercase().contains(query)
                || variables(&group.target())
                    .iter()
                    .any(|key| format!("${key}").to_lowercase().contains(query))
            {
                rows.push(Row::Group(group));
            }
        }
        let mut matches = types
            .iter()
            .enumerate()
            .filter(|(_, mime)| query.is_empty() || mime.to_ascii_lowercase().contains(query))
            .peekable();
        if matches.peek().is_some() {
            rows.push(Row::Heading("File types and links"));
            rows.extend(matches.map(|(index, _)| Row::Type(index)));
        }
        if rows.is_empty() {
            rows.push(Row::Empty("No matches found"));
        }
        Self::new(rows)
    }

    fn choices(catalog: &Catalog, target: &Target, query: &str) -> Self {
        let current = catalog.current(target);
        let mut apps = Vec::new();
        for (index, app) in catalog.apps.iter().enumerate() {
            if matches!(target, Target::Terminal) && !app.terminal {
                continue;
            }
            if !query.is_empty()
                && !app.name.to_lowercase().contains(query)
                && !app.id.to_lowercase().contains(query)
            {
                continue;
            }
            apps.push((Some(app.id.as_str()) != current, app.support(target), index));
        }
        // Catalog order breaks ties alphabetically, including duplicate names.
        apps.sort_unstable();
        let mut rows = vec![Row::Details];
        let mut previous = "";
        for (other, support, index) in apps {
            let label = match (other, support) {
                (false, _) => "Desktop default",
                (_, Support::Full) => "Suggested apps",
                (_, Support::Partial) => "Apps that support some of these types",
                (_, Support::Unknown) => "Other installed apps · Compatibility unknown",
            };
            if label != previous {
                rows.push(Row::Heading(label));
                previous = label;
            }
            rows.push(Row::App(index, !other));
        }
        if rows.len() == 1 {
            rows.push(Row::Empty(
                if query.is_empty() && matches!(target, Target::Terminal) {
                    "No installed launcher declares the TerminalEmulator category."
                } else {
                    "No matches found"
                },
            ));
        }
        Self::new(rows)
    }
}

pub(super) struct Defaults {
    catalog: Option<Catalog>,
    filter: Entity<TextInput>,
    app_filter: Entity<TextInput>,
    pub(super) command: Entity<TextInput>,
    variable: Option<Variable>,
    selection: Option<Selection>,
    overview: Results,
    choices: Results,
    lookups: BTreeMap<usize, gpui::Task<()>>,
}

impl Defaults {
    fn results(&self) -> &Results {
        if self.picking() {
            &self.choices
        } else {
            &self.overview
        }
    }

    pub(super) fn scroll_page(&self, down: bool) {
        let state = &self.results().state;
        let step = state.viewport_bounds().size.height * 0.9;
        state.scroll_by(if down { step } else { -step });
    }

    fn filter_results(&mut self, cx: &App) {
        let Some(catalog) = &self.catalog else { return };
        let query = self.search().read(cx).text().trim().to_lowercase();
        if let Some(selection) = &self.selection {
            self.choices = Results::choices(catalog, &selection.target, &query);
        } else {
            self.overview = Results::overview(&catalog.types, &query);
        }
    }

    // Tasks belong to this catalog. Replacing it cancels any in-flight lookups.
    fn request_handler(&mut self, index: usize, cx: &mut Context<Manager>) {
        let Some(catalog) = &self.catalog else { return };
        let mime = &catalog.types[index];
        if catalog.handlers.contains_key(mime) || self.lookups.contains_key(&index) {
            return;
        }
        let mime = mime.clone();
        let task = cx.background_spawn(async move {
            let handler = defaults::handler_id(&mime);
            (mime, handler)
        });
        self.lookups.insert(
            index,
            cx.spawn(async move |view, cx| {
                let (mime, handler) = task.await;
                let _ = view.update(cx, |this, cx| {
                    let Page::Defaults(page) = &mut this.page else {
                        return;
                    };
                    page.lookups.remove(&index);
                    if let Some(catalog) = &mut page.catalog {
                        let selected = page.selection.as_ref().is_some_and(|s| s.name == mime);
                        // A verified save may have finished while this lookup ran.
                        catalog.handlers.entry(mime).or_insert(handler);
                        if selected {
                            page.filter_results(cx);
                        }
                        if selected || !page.picking() {
                            cx.notify();
                        }
                    }
                });
            }),
        );
    }

    pub(super) fn picking(&self) -> bool {
        self.selection.is_some()
    }

    pub(super) fn search(&self) -> &Entity<TextInput> {
        if self.picking() {
            &self.app_filter
        } else {
            &self.filter
        }
    }
}

impl Manager {
    pub(super) fn load_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.flush_setting(window, cx);
        self.reset_scroll();
        self.focus.focus(window, cx);
        let filter = text_input("", "Search defaults, file types and links", window, cx);
        let app_filter = text_input("", "Search by app name or desktop ID", window, cx);
        let command = text_input("", "Command and optional arguments", window, cx);
        Self::commit_input(&command, window, cx);
        for input in [&filter, &app_filter] {
            Self::commit_input(input, window, cx);
            cx.subscribe(input, |this, input, event, cx| {
                if *event == InputEvent::Changed
                    && let Page::Defaults(page) = &mut this.page
                    && page.search() == &input
                {
                    page.filter_results(cx);
                    cx.notify();
                }
            })
            .detach();
        }
        self.page = Page::Defaults(Box::new(Defaults {
            catalog: None,
            filter,
            app_filter,
            command,
            variable: None,
            selection: None,
            overview: Results::new(Vec::new()),
            choices: Results::new(Vec::new()),
            lookups: BTreeMap::new(),
        }));
        self.perform(
            window,
            cx,
            || Ok(scan()),
            |this, catalog, _, cx| {
                if let Page::Defaults(page) = &mut this.page {
                    page.catalog = Some(catalog);
                    page.filter_results(cx);
                }
            },
        );
    }

    pub(super) fn close_app_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Page::Defaults(page) = &mut self.page {
            page.selection = None;
            page.variable = None;
            self.focus.focus(window, cx);
            cx.notify();
        }
    }

    fn choose_default(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Page::Defaults(page) = &self.page else {
            return;
        };
        let Some(selection) = page.selection.clone() else {
            return;
        };
        self.perform(
            window,
            cx,
            move || {
                defaults::set_default(&selection.target, &id)?;
                Ok((selection, id))
            },
            |this, (selection, id), window, cx| {
                if let Page::Defaults(page) = &mut this.page
                    && let Some(catalog) = &mut page.catalog
                {
                    // set_default has verified the write. Keep the existing index,
                    // measurements and scroll position rather than rescanning Linux.
                    match selection.target {
                        Target::Terminal => catalog.terminal = Some(id),
                        Target::Types(types) => {
                            for mime in types {
                                catalog.handlers.insert(mime, Some(id.clone()));
                            }
                        }
                    }
                    this.close_app_picker(window, cx);
                    this.toast = Some(Toast::new(
                        format!("Updated default for {}", selection.name),
                        false,
                    ));
                }
            },
        );
    }

    pub(super) fn default_apps(&self, page: &Defaults, cx: &mut Context<Self>) -> gpui::Div {
        if page.catalog.is_none() {
            return self
                .column()
                .child(self.heading("Default apps"))
                .child(self.setting_note("Finding installed applications…"));
        }
        let header = self
            .row()
            .when_some(page.selection.as_ref(), |row, _| {
                row.child(
                    IconButton::new("back", IconName::ArrowLeft)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Back to default apps")
                        .disabled(self.busy)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.close_app_picker(window, cx)),
                        ),
                )
            })
            .child(
                div().min_w_0().flex_1().child(
                    self.heading(
                        page.selection
                            .as_ref()
                            .map_or_else(|| "Default apps".to_owned(), |s| s.name.clone()),
                    )
                    .truncate(),
                ),
            )
            .when(!page.picking(), |row| {
                row.child(
                    IconButton::new("refresh-defaults", IconName::RefreshCw)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Refresh apps and defaults")
                        .disabled(self.busy)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.load_defaults(window, cx)),
                        ),
                )
            });
        let search = Input::new(page.search()).clearable().prefix(
            Icon::new(IconName::Search)
                .size(IconSize::Sm)
                .color(self.appearance.colors.text_muted.hsla()),
        );
        let state = page.results().state.clone();
        let previous_width = state.viewport_bounds().size.width;
        let estimated_height = px(if page.picking() { 78. } else { 55. });
        let content = list(
            state.clone(),
            cx.processor(|this, index, _, cx| this.default_list_item(index, cx)),
        );
        self.column()
            .size_full()
            .child(header.flex_none())
            .when_some(page.selection.as_ref(), |body, selection| {
                let keys = variables(&selection.target);
                body.when(!keys.is_empty(), |body| {
                    body.child(self.variable_tabs(page, keys, cx))
                })
            })
            .child(search)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(content.size_full())
                    .child(Scrollbar::new("defaults-scrollbar", &state, Axis::Vertical))
                    .on_children_prepainted(move |_, window, _| {
                        // GPUI clears height hints on first layout and width changes.
                        // Restore them after layout so fast scrolling across unvisited
                        // rows covers the right distance, even after a scrollbar jump.
                        if state.viewport_bounds().size.width != previous_width {
                            state.clone().with_uniform_item_height(estimated_height);
                            window.request_animation_frame();
                        }
                    }),
            )
    }

    fn default_list_item(&mut self, index: usize, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Page::Defaults(page) = &mut self.page else {
            return div().into_any_element();
        };
        let row = page.results().rows[index];
        if let Row::Type(i) = row {
            page.request_handler(i, cx);
        }
        self.render_default_row(row, cx)
    }

    fn render_default_row(&self, row: Row, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Page::Defaults(page) = &self.page else {
            return div().into_any_element();
        };
        let Some(catalog) = &page.catalog else {
            return div().into_any_element();
        };
        let item = div().w_full().pr_3().pb_2();
        match row {
            Row::Group(group) => {
                let selection = Selection {
                    name: group.name.into(),
                    target: group.target(),
                };
                item.child(self.default_row(catalog, selection, group.icon, group.description, cx))
            }
            Row::Type(i) => {
                let mime = &catalog.types[i];
                let icon = if mime.starts_with("x-scheme-handler/") {
                    IconName::Link
                } else {
                    IconName::File
                };
                let selection = Selection {
                    name: mime.clone(),
                    target: Target::Types(vec![mime.clone()]),
                };
                item.child(self.default_row(catalog, selection, icon, "", cx))
            }
            Row::Details => {
                if let Some(variable) = &page.variable {
                    item.child(self.variable_editor(page, variable, cx))
                } else if let Some(selection) = &page.selection {
                    let target = &selection.target;
                    item.child(self.default_scope(target, catalog)).when_some(
                        environment_note(variables(target)),
                        |item, note| {
                            item.child(
                                self.row()
                                    .pt_2()
                                    .child(Icon::new(IconName::Info).size(IconSize::Sm))
                                    .child(self.setting_note(note).flex_1().min_w_0()),
                            )
                        },
                    )
                } else {
                    item
                }
            }
            Row::Heading(label) => item.child(self.setting_note(label).pt_1()),
            Row::App(i, active) => item.child(self.default_choice(
                &catalog.apps[i],
                active,
                page.variable.is_some(),
                cx,
            )),
            Row::Empty(label) => item.child(EmptyState::new("no-results", IconName::Search, label)),
        }
        .into_any_element()
    }

    fn variable_tabs(
        &self,
        page: &Defaults,
        keys: &'static [&'static str],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = page.variable.as_ref().map_or("desktop", |v| v.key);
        let mut tabs = SegmentedControl::new("default-source", active)
            .size(ControlSize::Lg)
            .segment("desktop", "Desktop default", None);
        for &key in keys {
            tabs = tabs.segment(key, format!("${key}"), None);
        }
        let view = cx.weak_entity();
        tabs.on_change(move |value, window, cx| {
            let _ = view.update(cx, |this, cx| {
                if this.busy || value.as_ref() == active {
                    return;
                }
                let key = keys.iter().copied().find(|key| *key == value.as_ref());
                match key.map(Variable::load).transpose() {
                    Ok(variable) => this.show_variable(variable, window, cx),
                    Err(error) => this.error(error),
                }
                cx.notify();
            });
        })
    }

    fn show_variable(
        &mut self,
        variable: Option<Variable>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Page::Defaults(page) = &mut self.page else {
            return;
        };
        page.variable = variable;
        page.app_filter
            .update(cx, |input, cx| input.set_text("", cx));
        page.filter_results(cx);
        if let Some(variable) = &page.variable {
            page.command.update(cx, |input, cx| {
                input.set_label(format!("Command for ${}", variable.key), cx);
                input.set_text(variable.saved.clone().unwrap_or_default(), cx);
            });
        }
        self.focus.focus(window, cx);
    }

    fn save_variable(&mut self, remove: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Page::Defaults(page) = &self.page else {
            return;
        };
        let Some(variable) = page.variable.clone() else {
            return;
        };
        let command = (!remove).then(|| page.command.read(cx).text().trim().to_owned());
        self.perform(
            window,
            cx,
            move || variable.save(command.as_deref()),
            move |this, variable, window, cx| {
                let key = variable.key;
                let message = if remove {
                    format!("Removed Twck’s ${key} override")
                } else {
                    format!("Saved ${key} for user services")
                };
                this.toast = Some(Toast::new(message, false));
                this.show_variable(Some(variable), window, cx);
            },
        );
    }

    fn variable_editor(
        &self,
        page: &Defaults,
        variable: &Variable,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let session = variable.session.as_deref().unwrap_or("Not set");
        self.card(self.column()).p_3().gap_2()
            .child(self.row()
                .child(div().flex_none().font_weight(gpui::FontWeight::SEMIBOLD).child(format!("${} override", variable.key)))
                .child(self.setting_note(format!("This session · {session}")).flex_1().min_w_0().truncate()))
            .child(Input::new(&page.command).clearable())
            .when(variable.differs_from_session(), |card| {
                card.child(self.row()
                    .child(Icon::new(IconName::TriangleAlert).size(IconSize::Sm))
                    .child(self.setting_note("The saved command differs from this session. If it still differs after signing back in, check your shell and desktop settings for overrides.").flex_1().min_w_0()))
            })
            .child(self.setting_note("Twck saves to environment.d/99-twck.conf. Sign out and back in to apply changes to user services."))
            .child(self.row().justify_end()
                .when(variable.saved.is_some(), |row| row.child(
                    Button::new("remove-override", "Remove Twck override")
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.save_variable(true, window, cx)))
                ))
                .child(Button::new("save-override", "Save override")
                    .primary()
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, window, cx| this.save_variable(false, window, cx)))))
    }

    fn default_scope(&self, target: &Target, catalog: &Catalog) -> gpui::Div {
        let Target::Types(types) = target else {
            return self.setting_note(if catalog.terminal_helper {
                "Used by programs that open a terminal through xdg-terminal-exec."
            } else {
                "Saves an XDG terminal preference. Install xdg-terminal-exec to use it with compatible programs."
            });
        };
        if !catalog.mixed(target) {
            let names = types
                .iter()
                .map(|mime| type_label(mime))
                .collect::<Vec<_>>()
                .join(", ");
            return self.setting_note(format!("Choose an app to open {names}"));
        }
        let rows = types.iter().map(|mime| {
            let name = catalog
                .handler(mime)
                .map(|id| catalog.app(id).map_or(id, |app| &app.name))
                .unwrap_or("Not set");
            self.row()
                .justify_between()
                .child(self.setting_note(type_label(mime)).truncate())
                .child(div().text_sm().truncate().child(name.to_owned()))
        });
        self.card(div().flex().flex_col().p_3())
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Choosing an app replaces these defaults"),
            )
            .children(rows)
    }

    fn default_row(
        &self,
        catalog: &Catalog,
        selection: Selection,
        icon: IconName,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = &self.appearance.colors;
        let accent = palette.accent_primary.hsla();
        let hover = palette.surface.hsla().blend(accent.opacity(0.13));
        let current = catalog.current(&selection.target);
        let app = current.and_then(|id| catalog.app(id));
        let name = app.map(|a| a.name.as_str()).or(current).unwrap_or_else(|| {
            if description.is_empty() && !catalog.handlers.contains_key(&selection.name) {
                "…"
            } else if catalog.mixed(&selection.target) {
                "Varies by type"
            } else {
                "Not set"
            }
        });
        self.card(self.row())
            .id(SharedString::from(selection.name.clone()))
            .w_full()
            .p_3()
            .gap_3()
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .child(Icon::new(icon).color(accent))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(selection.name.clone()),
                    )
                    .when(!description.is_empty(), |col| {
                        col.child(self.setting_note(description).truncate())
                    }),
            )
            .when_some(app.and_then(|app| app.icon.clone()), |row, path| {
                row.child(DesktopIcon {
                    icon: Some(path),
                    size: 22.,
                })
            })
            .child(
                div()
                    .min_w_0()
                    .max_w(relative(0.38))
                    .truncate()
                    .when(current.is_none(), |label| {
                        label.text_color(palette.text_muted.hsla())
                    })
                    .child(name.to_owned()),
            )
            .child(
                Icon::new(IconName::ChevronRight)
                    .size(IconSize::Sm)
                    .color(palette.text_muted.hsla()),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.busy
                    && let Page::Defaults(page) = &mut this.page
                {
                    page.selection = Some(selection.clone());
                    page.app_filter
                        .update(cx, |input, cx| input.set_text("", cx));
                    page.filter_results(cx);
                    window.focus(&page.app_filter.read(cx).focus().clone(), cx);
                    cx.notify();
                }
            }))
    }

    fn default_choice(
        &self,
        app: &Application,
        active: bool,
        editing_variable: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = app.id.clone();
        let palette = &self.appearance.colors;
        self.card(self.row())
            .id(SharedString::from(id.clone()))
            .p_3()
            .gap_3()
            .w_full()
            .child(DesktopIcon {
                icon: app.icon.clone(),
                size: 32.,
            })
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .truncate()
                            .child(app.name.clone()),
                    )
                    .child(self.setting_note(id.clone()).truncate()),
            )
            .when(active, |row| {
                row.child(Icon::new(IconName::CircleCheck).color(palette.accent_primary.hsla()))
            })
            .child(if editing_variable {
                let command = app.command.clone();
                Button::new("use-command", "Use command")
                    .disabled(self.busy || command.is_none())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(command) = &command
                            && let Page::Defaults(page) = &this.page
                        {
                            page.command
                                .update(cx, |input, cx| input.set_text(command.clone(), cx));
                            page.choices.state.scroll_to(Default::default());
                            window.focus(&page.command.read(cx).focus().clone(), cx);
                            cx.notify();
                        }
                    }))
            } else {
                // The current app can be a system fallback. Allow pinning it explicitly.
                Button::new(
                    "set-default",
                    if active { "Always use" } else { "Set default" },
                )
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_default(id.clone(), window, cx)
                }))
            })
    }
}

// Icon theme lookups can involve hundreds of filesystem probes. Defer them
// until a row is rendered, and let GPUI cache the result between views.
#[derive(IntoElement)]
struct DesktopIcon {
    icon: Option<String>,
    size: f32,
}

impl Asset for DesktopIcon {
    type Source = String;
    type Output = Option<PathBuf>;

    fn load(name: String, _: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let path = PathBuf::from(&name);
        async move {
            if path.is_absolute() {
                return path.is_file().then_some(path);
            }
            freedesktop_icons::lookup(&name).with_size(32).find()
        }
    }
}

impl RenderOnce for DesktopIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let path = self
            .icon
            .and_then(|name| window.use_asset::<Self>(&name, cx).flatten());
        let mark = match path {
            Some(path) => app_icon(path, self.size).into_any_element(),
            None => Icon::new(IconName::AppWindow).into_any_element(),
        };
        div()
            .size(px(self.size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(mark)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_indexes_every_type_before_scrolling() {
        let types: Vec<_> = (0..2048).map(|i| format!("application/test-{i}")).collect();
        let all = Results::overview(&types, "");
        assert_eq!(all.state.item_count(), GROUPS.len() + 1 + types.len());
        assert!(matches!(all.rows.last(), Some(Row::Type(2047))));

        let filtered = Results::overview(&types, "test-2047");
        assert!(matches!(
            filtered.rows.as_slice(),
            [Row::Heading(_), Row::Type(2047)]
        ));
        assert_eq!(filtered.state.item_count(), 2);
    }

    #[test]
    fn overview_search_keeps_groups_and_empty_results_distinct() {
        let terminal = Results::overview(&[], "$terminal");
        assert!(
            matches!(terminal.rows.as_slice(), [Row::Group(group)] if group.name == "Terminal")
        );
        let missing = Results::overview(&[], "no-such-type");
        assert!(matches!(missing.rows.as_slice(), [Row::Empty(_)]));
    }
}
