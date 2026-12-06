use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Render, SharedString, Styled, WeakEntity, Window, div,
};
use dbsutra_ui::dock::{Panel, PanelControl, PanelEvent};

use crate::workspace::DBSutraWorkspace;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkspaceSection {
    Explorer,
    QueryEditor,
    DataGrid,
    Plan,
    SqlDiff,
    History,
    Inspector,
    Ddl,
    Customize,
    Tools,
}

impl WorkspaceSection {
    pub const fn panel_id_name(self) -> &'static str {
        match self {
            Self::Explorer => "DBSutraExplorerPanel",
            Self::QueryEditor => "DBSutraQueryEditorPanel",
            Self::DataGrid => "DBSutraDataGridPanel",
            Self::Plan => "DBSutraPlanPanel",
            Self::SqlDiff => "DBSutraSqlDiffPanel",
            Self::History => "DBSutraHistoryPanel",
            Self::Inspector => "DBSutraInspectorPanel",
            Self::Ddl => "DBSutraDdlPanel",
            Self::Customize => "DBSutraCustomizePanel",
            Self::Tools => "DBSutraToolsPanel",
        }
    }

    pub fn from_panel_id_name(id: &str) -> Option<Self> {
        match id {
            "DBSutraExplorerPanel" => Some(Self::Explorer),
            "DBSutraQueryEditorPanel" => Some(Self::QueryEditor),
            "DBSutraDataGridPanel" => Some(Self::DataGrid),
            "DBSutraPlanPanel" => Some(Self::Plan),
            "DBSutraSqlDiffPanel" => Some(Self::SqlDiff),
            "DBSutraHistoryPanel" => Some(Self::History),
            "DBSutraInspectorPanel" => Some(Self::Inspector),
            "DBSutraDdlPanel" => Some(Self::Ddl),
            "DBSutraCustomizePanel" => Some(Self::Customize),
            "DBSutraToolsPanel" => Some(Self::Tools),
            _ => None,
        }
    }

    pub fn title_label(self) -> &'static str {
        match self {
            Self::Explorer => "Explorer",
            Self::QueryEditor => "SQL Console",
            Self::DataGrid => "Data Grid",
            Self::Plan => "Execution Plan",
            Self::SqlDiff => "Staged SQL Diff",
            Self::History => "History",
            Self::Inspector => "Inspector & FK",
            Self::Ddl => "DDL & Routines",
            Self::Customize => "UI & Theme Studio",
            Self::Tools => "Tools & Rhai",
        }
    }
}

pub struct WorkspaceDockPanel {
    section: WorkspaceSection,
    workspace: WeakEntity<DBSutraWorkspace>,
    focus_handle: FocusHandle,
}

impl WorkspaceDockPanel {
    pub fn new(
        section: WorkspaceSection,
        workspace: WeakEntity<DBSutraWorkspace>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            section,
            workspace,
            focus_handle: cx.focus_handle(),
        }
    }
}

impl EventEmitter<PanelEvent> for WorkspaceDockPanel {}

impl Focusable for WorkspaceDockPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Panel for WorkspaceDockPanel {
    fn panel_name(&self) -> &'static str {
        self.section.panel_id_name()
    }

    fn title(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = self.section.title_label();
        if let Some(ws) = self.workspace.upgrade() {
            let label = ws.read(cx).panel_dynamic_title(self.section, cx);
            SharedString::from(label)
        } else {
            SharedString::from(base)
        }
    }

    fn tab_name(&self, cx: &App) -> Option<SharedString> {
        if let Some(ws) = self.workspace.upgrade() {
            Some(SharedString::from(ws.read(cx).panel_dynamic_title(self.section, cx)))
        } else {
            Some(SharedString::from(self.section.title_label()))
        }
    }

    fn closable(&self, _cx: &App) -> bool {
        false
    }

    fn zoomable(&self, _cx: &App) -> Option<PanelControl> {
        Some(PanelControl::Both)
    }

    fn inner_padding(&self, _cx: &App) -> bool {
        false
    }
}

impl Render for WorkspaceDockPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(ws) = self.workspace.upgrade() else {
            return div().into_any_element();
        };
        let section = self.section;
        let (content, forward_target) = ws.update(cx, |workspace, cx| {
            let elem = workspace.render_dock_section(section, window, cx);
            let fwd = if matches!(section, WorkspaceSection::QueryEditor | WorkspaceSection::DataGrid) {
                workspace.section_focus_handle(section, cx)
            } else {
                None
            };
            (elem, fwd)
        });
        let panel_focus = self.focus_handle.clone();
        if panel_focus.is_focused(window)
            && let Some(target) = forward_target
            && !target.is_focused(window)
        {
            window.defer(cx, move |window, _cx| {
                target.focus(window);
            });
        }
        div()
            .size_full()
            .track_focus(&panel_focus)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !matches!(section, WorkspaceSection::QueryEditor | WorkspaceSection::DataGrid)
                    && !panel_focus.contains_focused(window, cx)
                {
                    panel_focus.focus(window);
                }
            })
            .child(content)
            .into_any_element()
    }
}
