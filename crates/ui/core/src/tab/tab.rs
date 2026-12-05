use std::rc::Rc;

use crate::{h_flex, ActiveTheme, Icon, IconName, Selectable, Sizable, Size, StyledExt};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, Div, Edges, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, px, relative, rems,
};

/// Tab variants.
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash)]
pub enum TabVariant {
    #[default]
    Tab,
    Outline,
    Pill,
    Segmented,
    Underline,
}

#[allow(dead_code)]
struct TabStyle {
    borders: Edges<Pixels>,
    border_color: Hsla,
    bg: Hsla,
    fg: Hsla,
    radius: Pixels,
    shadow: bool,
    inner_bg: Hsla,
    inner_radius: Pixels,
}

impl Default for TabStyle {
    fn default() -> Self {
        TabStyle {
            borders: Edges::all(px(0.)),
            border_color: gpui::transparent_white(),
            bg: gpui::transparent_white(),
            fg: gpui::transparent_white(),
            radius: px(0.),
            shadow: false,
            inner_bg: gpui::transparent_white(),
            inner_radius: px(0.),
        }
    }
}

impl TabVariant {
    pub(crate) fn height(&self, size: Size) -> Pixels {
        match size {
            Size::XSmall => match self {
                TabVariant::Underline => px(26.),
                _ => px(20.),
            },
            Size::Small => match self {
                TabVariant::Underline => px(30.),
                _ => px(24.),
            },
            Size::Large => match self {
                TabVariant::Underline => px(44.),
                _ => px(36.),
            },
            _ => match self {
                TabVariant::Underline => px(36.),
                _ => px(32.),
            },
        }
    }

    fn inner_height(&self, size: Size) -> Pixels {
        match size {
            Size::XSmall => match self {
                TabVariant::Tab | TabVariant::Outline | TabVariant::Pill => px(18.),
                TabVariant::Segmented => px(16.),
                TabVariant::Underline => px(20.),
            },
            Size::Small => match self {
                TabVariant::Tab | TabVariant::Outline | TabVariant::Pill => px(22.),
                TabVariant::Segmented => px(20.),
                TabVariant::Underline => px(22.),
            },
            Size::Large => match self {
                TabVariant::Tab | TabVariant::Outline | TabVariant::Pill => px(36.),
                TabVariant::Segmented => px(28.),
                TabVariant::Underline => px(32.),
            },
            _ => match self {
                TabVariant::Tab => px(30.),
                TabVariant::Outline | TabVariant::Pill => px(26.),
                TabVariant::Segmented => px(24.),
                TabVariant::Underline => px(26.),
            },
        }
    }

    /// Default px(12) to match panel px_3, See [`crate::dock::TabPanel`]
    fn inner_paddings(&self, size: Size) -> Edges<Pixels> {
        let mut padding_x = match size {
            Size::XSmall => px(8.),
            Size::Small => px(10.),
            Size::Large => px(16.),
            _ => px(12.),
        };

        if matches!(self, TabVariant::Underline) {
            padding_x = px(0.);
        }

        Edges {
            left: padding_x,
            right: padding_x,
            ..Default::default()
        }
    }

    fn inner_margins(&self, size: Size) -> Edges<Pixels> {
        match size {
            Size::XSmall => match self {
                TabVariant::Underline => Edges {
                    top: px(1.),
                    bottom: px(2.),
                    ..Default::default()
                },
                _ => Edges::all(px(0.)),
            },
            Size::Small => match self {
                TabVariant::Underline => Edges {
                    top: px(2.),
                    bottom: px(3.),
                    ..Default::default()
                },
                _ => Edges::all(px(0.)),
            },
            Size::Large => match self {
                TabVariant::Underline => Edges {
                    top: px(5.),
                    bottom: px(6.),
                    ..Default::default()
                },
                _ => Edges::all(px(0.)),
            },
            _ => match self {
                TabVariant::Underline => Edges {
                    top: px(3.),
                    bottom: px(4.),
                    ..Default::default()
                },
                _ => Edges::all(px(0.)),
            },
        }
    }

    fn normal(&self, cx: &App) -> TabStyle {
        match self {
            TabVariant::Tab => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().tab_bar,
                border_color: cx.theme().border,
                borders: Edges {
                    bottom: px(1.),
                    ..Default::default()
                },
                ..Default::default()
            },
            TabVariant::Outline => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().transparent,
                borders: Edges::all(px(1.)),
                border_color: cx.theme().border,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Pill => TabStyle {
                fg: cx.theme().foreground,
                bg: cx.theme().transparent,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Segmented => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().transparent,
                inner_radius: cx.theme().radius,
                ..Default::default()
            },
            TabVariant::Underline => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().transparent,
                radius: px(0.),
                inner_bg: cx.theme().transparent,
                inner_radius: cx.theme().radius,
                borders: Edges {
                    bottom: px(2.),
                    ..Default::default()
                },
                border_color: cx.theme().transparent,
                ..Default::default()
            },
        }
    }

    fn hovered(&self, selected: bool, cx: &App) -> TabStyle {
        match self {
            TabVariant::Tab => TabStyle {
                fg: cx.theme().tab_active_foreground,
                bg: cx.theme().tab_active.opacity(0.45),
                border_color: cx.theme().border,
                borders: Edges {
                    bottom: px(1.),
                    ..Default::default()
                },
                ..Default::default()
            },
            TabVariant::Outline => TabStyle {
                fg: cx.theme().secondary_foreground,
                bg: cx.theme().secondary_hover,
                borders: Edges::all(px(1.)),
                border_color: cx.theme().border,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Pill => TabStyle {
                fg: cx.theme().secondary_foreground,
                bg: cx.theme().secondary,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Segmented => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().transparent,
                inner_bg: if selected {
                    cx.theme().background
                } else {
                    cx.theme().transparent
                },
                inner_radius: cx.theme().radius,
                ..Default::default()
            },
            TabVariant::Underline => TabStyle {
                fg: cx.theme().tab_foreground,
                bg: cx.theme().transparent,
                radius: px(0.),
                inner_bg: cx.theme().transparent,
                inner_radius: cx.theme().radius,
                borders: Edges {
                    bottom: px(2.),
                    ..Default::default()
                },
                border_color: cx.theme().transparent,
                ..Default::default()
            },
        }
    }

    fn selected(&self, cx: &App) -> TabStyle {
        match self {
            TabVariant::Tab => TabStyle {
                fg: cx.theme().tab_active_foreground,
                bg: cx.theme().tab_active,
                border_color: cx.theme().border,
                borders: Edges {
                    top: px(1.),
                    right: px(1.),
                    bottom: px(0.),
                    left: px(1.),
                },
                ..Default::default()
            },
            TabVariant::Outline => TabStyle {
                fg: cx.theme().primary,
                bg: cx.theme().transparent,
                borders: Edges::all(px(1.)),
                border_color: cx.theme().primary,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Pill => TabStyle {
                fg: cx.theme().primary_foreground,
                bg: cx.theme().primary,
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Segmented => TabStyle {
                fg: cx.theme().tab_active_foreground,
                bg: cx.theme().transparent,
                inner_radius: cx.theme().radius,
                inner_bg: cx.theme().background,
                shadow: true,
                ..Default::default()
            },
            TabVariant::Underline => TabStyle {
                fg: cx.theme().tab_active_foreground,
                bg: cx.theme().transparent,
                borders: Edges {
                    bottom: px(2.),
                    ..Default::default()
                },
                border_color: cx.theme().primary,
                ..Default::default()
            },
        }
    }

    fn disabled(&self, selected: bool, cx: &App) -> TabStyle {
        match self {
            TabVariant::Tab => TabStyle {
                fg: cx.theme().muted_foreground,
                bg: cx.theme().tab_bar,
                border_color: if selected {
                    cx.theme().border
                } else {
                    cx.theme().transparent
                },
                borders: Edges {
                    top: px(1.),
                    left: px(1.),
                    right: px(1.),
                    ..Default::default()
                },
                ..Default::default()
            },
            TabVariant::Outline => TabStyle {
                fg: cx.theme().muted_foreground,
                bg: cx.theme().transparent,
                borders: Edges::all(px(1.)),
                border_color: if selected {
                    cx.theme().primary
                } else {
                    cx.theme().border
                },
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Pill => TabStyle {
                fg: if selected {
                    cx.theme().primary_foreground.opacity(0.5)
                } else {
                    cx.theme().muted_foreground
                },
                bg: if selected {
                    cx.theme().primary.opacity(0.5)
                } else {
                    cx.theme().transparent
                },
                radius: cx.theme().radius_pill(),
                ..Default::default()
            },
            TabVariant::Segmented => TabStyle {
                fg: cx.theme().muted_foreground,
                bg: cx.theme().tab_bar,
                inner_bg: if selected {
                    cx.theme().background
                } else {
                    cx.theme().transparent
                },
                inner_radius: cx.theme().radius,
                ..Default::default()
            },
            TabVariant::Underline => TabStyle {
                fg: cx.theme().muted_foreground,
                bg: cx.theme().transparent,
                radius: cx.theme().radius,
                border_color: if selected {
                    cx.theme().border
                } else {
                    cx.theme().transparent
                },
                borders: Edges {
                    bottom: px(2.),
                    ..Default::default()
                },
                ..Default::default()
            },
        }
    }
}

/// A Tab element for the [`super::TabBar`].
#[derive(IntoElement)]
pub struct Tab {
    id: ElementId,
    base: Div,
    pub(super) label: Option<SharedString>,
    icon: Option<Icon>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    children: Vec<AnyElement>,
    variant: TabVariant,
    size: Size,
    pub(super) disabled: bool,
    pub(super) selected: bool,
    is_first_tab: bool,
    draw_self_right_flare: bool,
    focus_accent: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl From<&'static str> for Tab {
    fn from(label: &'static str) -> Self {
        Self::new().label(label)
    }
}

impl From<String> for Tab {
    fn from(label: String) -> Self {
        Self::new().label(label)
    }
}

impl From<SharedString> for Tab {
    fn from(label: SharedString) -> Self {
        Self::new().label(label)
    }
}

impl From<Icon> for Tab {
    fn from(icon: Icon) -> Self {
        Self::default().icon(icon)
    }
}

impl From<IconName> for Tab {
    fn from(icon_name: IconName) -> Self {
        Self::default().icon(Icon::new(icon_name))
    }
}

impl Default for Tab {
    fn default() -> Self {
        Self {
            id: ElementId::Integer(0),
            base: div(),
            label: None,
            icon: None,
            children: Vec::new(),
            disabled: false,
            selected: false,
            is_first_tab: false,
            draw_self_right_flare: true,
            focus_accent: false,
            prefix: None,
            suffix: None,
            variant: TabVariant::default(),
            size: Size::default(),
            on_click: None,
        }
    }
}

impl Tab {
    /// Create a new tab with a label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set label for the tab.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Set icon for the tab.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set Tab Variant.
    pub fn with_variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Use Pill variant.
    pub fn pill(mut self) -> Self {
        self.variant = TabVariant::Pill;
        self
    }

    /// Use outline variant.
    pub fn outline(mut self) -> Self {
        self.variant = TabVariant::Outline;
        self
    }

    /// Use Segmented variant.
    pub fn segmented(mut self) -> Self {
        self.variant = TabVariant::Segmented;
        self
    }

    /// Use Underline variant.
    pub fn underline(mut self) -> Self {
        self.variant = TabVariant::Underline;
        self
    }

    /// Set the left side of the tab
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Set the right side of the tab
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// Set disabled state to the tab, default false.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark whether this is the first tab (`ix == 0`), suppressing left-side flare/gap.
    pub(super) fn first_tab(mut self, first: bool) -> Self {
        self.is_first_tab = first;
        self
    }

    pub(super) fn draw_self_right_flare(mut self, draw: bool) -> Self {
        self.draw_self_right_flare = draw;
        self
    }

    /// Kept for caller compatibility; active tab styling uses surface contrast without top bar.
    pub fn focus_accent(mut self, focus_accent: bool) -> Self {
        self.focus_accent = focus_accent;
        self
    }

    /// Set the click handler for the tab.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// Set id to the tab.
    pub(super) fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl ParentElement for Tab {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Selectable for Tab {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl InteractiveElement for Tab {
    fn interactivity(&mut self) -> &mut gpui::Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Tab {}

impl Styled for Tab {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        self.base.style()
    }
}

impl Sizable for Tab {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Paint an inverse bottom concave quarter-circle fillet (`flare_r` x `flare_r`) when `flare_r > 0`,
/// filling with `fill` (`tab_active`) and stroking a continuous 1px `border_color` arc.
pub fn tab_flare_corner(
    is_left: bool,
    flare_r: Pixels,
    fill: Hsla,
    border_color: Hsla,
) -> AnyElement {
    tab_flare_corner_positioned(is_left, false, flare_r, fill, border_color)
}

/// Paint an active tab's right bottom inverse flare positioned at `.left_0().bottom_0()`
/// inside the immediately following sibling so natural paint order never occludes it.
pub fn tab_flare_corner_on_next(
    flare_r: Pixels,
    fill: Hsla,
    border_color: Hsla,
) -> AnyElement {
    tab_flare_corner_positioned(false, true, flare_r, fill, border_color)
}

fn tab_flare_corner_positioned(
    is_left: bool,
    align_left_zero: bool,
    flare_r: Pixels,
    fill: Hsla,
    border_color: Hsla,
) -> AnyElement {
    if flare_r <= px(0.5) {
        return div().into_any_element();
    }
    div()
        .absolute()
        .bottom_0()
        .when(align_left_zero, |d| d.left_0())
        .when(!align_left_zero && is_left, |d| d.left(-flare_r))
        .when(!align_left_zero && !is_left, |d| d.right(-flare_r))
        .w(flare_r)
        .h(flare_r)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let o = bounds.origin;
                    let w = bounds.size.width;
                    let h = bounds.size.height;
                    let k = 0.55228_f32;
                    let half = px(0.5);

                    let mut fill_b = PathBuilder::fill();
                    let mut stroke_b = PathBuilder::stroke(px(1.0));
                    if is_left {
                        // Bottom-left concave wedge filled up to tab edge (o.x + w)
                        fill_b.move_to(point(o.x + w, o.y));
                        fill_b.line_to(point(o.x + w, o.y + h));
                        fill_b.line_to(point(o.x, o.y + h));
                        fill_b.cubic_bezier_to(
                            point(o.x + w, o.y),
                            point(o.x + w * k, o.y + h - half),
                            point(o.x + w - half, o.y + h * k),
                        );

                        stroke_b.move_to(point(o.x, o.y + h - half));
                        stroke_b.cubic_bezier_to(
                            point(o.x + w - half, o.y),
                            point(o.x + w * k, o.y + h - half),
                            point(o.x + w - half, o.y + h * k),
                        );
                    } else {
                        // Bottom-right concave wedge filled from tab edge (o.x)
                        fill_b.move_to(point(o.x, o.y));
                        fill_b.line_to(point(o.x, o.y + h));
                        fill_b.line_to(point(o.x + w, o.y + h));
                        fill_b.cubic_bezier_to(
                            point(o.x, o.y),
                            point(o.x + w * (1.0 - k), o.y + h - half),
                            point(o.x + half, o.y + h * k),
                        );

                        stroke_b.move_to(point(o.x + half, o.y));
                        stroke_b.cubic_bezier_to(
                            point(o.x + w, o.y + h - half),
                            point(o.x + half, o.y + h * k),
                            point(o.x + w * (1.0 - k), o.y + h - half),
                        );
                    }
                    if let Ok(path) = fill_b.build() {
                        window.paint_path(path, fill);
                    }
                    if let Ok(path) = stroke_b.build() {
                        window.paint_path(path, border_color);
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

impl RenderOnce for Tab {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut tab_style = if self.selected {
            self.variant.selected(cx)
        } else {
            self.variant.normal(cx)
        };
        let mut hover_style = self.variant.hovered(self.selected, cx);
        if self.disabled {
            tab_style = self.variant.disabled(self.selected, cx);
            hover_style = self.variant.disabled(self.selected, cx);
        }
        let inner_paddings = self.variant.inner_paddings(self.size);
        let inner_margins = self.variant.inner_margins(self.size);
        let inner_height = self.variant.inner_height(self.size);
        let height = self.variant.height(self.size);
        let is_browser_tab = self.variant == TabVariant::Tab;
        let top_right_radius = if is_browser_tab {
            cx.theme().radius.min(px(10.))
        } else {
            tab_style.radius
        };
        let top_left_radius = if is_browser_tab && self.is_first_tab {
            cx.theme().panel_radius.min(px(12.))
        } else {
            top_right_radius
        };
        let flare_r = if is_browser_tab && cx.theme().radius > px(0.1) {
            cx.theme().radius.min(px(8.))
        } else {
            px(0.)
        };

        let border_left = if is_browser_tab && self.is_first_tab {
            px(0.)
        } else {
            tab_style.borders.left
        };
        let hover_border_left = if is_browser_tab && self.is_first_tab {
            px(0.)
        } else {
            hover_style.borders.left
        };
        let border_top = if is_browser_tab && self.selected && cx.theme().panel_gap > px(0.) {
            px(0.)
        } else {
            tab_style.borders.top
        };
        let use_curved_canvas = is_browser_tab && self.selected && flare_r > px(0.5);
        let panel_has_gap = cx.theme().panel_gap > px(0.);
        let bg_paint = tab_style.bg;
        let border_paint = tab_style.border_color;
        let is_first = self.is_first_tab;

        self.base
            .id(self.id)
            .flex()
            .flex_wrap()
            .gap_1()
            .items_center()
            .flex_shrink_0()
            .when(!is_browser_tab, |this| this.overflow_hidden())
            .h(height)
            .text_color(tab_style.fg)
            .map(|this| match self.size {
                Size::XSmall => this.text_size(rems(0.74)),
                Size::Large => this.text_size(rems(0.92)),
                _ => this.text_size(rems(0.80)),
            })
            .when(!use_curved_canvas, |this| this.bg(tab_style.bg))
            .relative()
            .when(!use_curved_canvas, |this| {
                this.border_l(border_left)
                    .border_r(tab_style.borders.right)
                    .border_t(border_top)
                    .border_b(tab_style.borders.bottom)
                    .border_color(tab_style.border_color)
            })
            .when(is_browser_tab && !use_curved_canvas, |this| {
                this.rounded_tl(top_left_radius)
                    .rounded_tr(top_right_radius)
                    .rounded_bl(px(0.))
                    .rounded_br(px(0.))
            })
            .when(use_curved_canvas, |this| {
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let x0 = bounds.origin.x;
                            let y0 = bounds.origin.y;
                            let x1 = x0 + bounds.size.width;
                            let y1 = y0 + bounds.size.height;
                            let tl = top_left_radius.min(bounds.size.height * 0.5).min(bounds.size.width * 0.45);
                            let tr = top_right_radius.min(bounds.size.height * 0.5).min(bounds.size.width * 0.45);
                            let fl = if is_first { px(0.) } else { flare_r.min(bounds.size.height * 0.45) };
                            let fr = flare_r.min(bounds.size.height * 0.45);
                            let k = 0.55228_f32;
                            let half = px(0.5);

                            let mut fill_b = PathBuilder::fill();
                            fill_b.move_to(point(x0, y1));
                            fill_b.line_to(point(x0, y0 + tl));
                            if tl > px(0.5) {
                                fill_b.cubic_bezier_to(
                                    point(x0 + tl, y0),
                                    point(x0, y0 + tl * (1.0 - k)),
                                    point(x0 + tl * (1.0 - k), y0),
                                );
                            }
                            fill_b.line_to(point(x1 - tr, y0));
                            if tr > px(0.5) {
                                fill_b.cubic_bezier_to(
                                    point(x1, y0 + tr),
                                    point(x1 - tr * (1.0 - k), y0),
                                    point(x1, y0 + tr * (1.0 - k)),
                                );
                            }
                            fill_b.line_to(point(x1, y1));
                            fill_b.line_to(point(x0, y1));
                            if let Ok(path) = fill_b.build() {
                                window.paint_path(path, bg_paint);
                            }

                            let mut stroke_b = PathBuilder::stroke(px(1.0));
                            if is_first && panel_has_gap {
                                // TabPanel outer border already paints top & top-left corner
                                stroke_b.move_to(point(x1 - tr, y0 + half));
                            } else {
                                if is_first {
                                    stroke_b.move_to(point(x0 + half, y1));
                                } else {
                                    stroke_b.move_to(point(x0 + half, y1 - fl));
                                }
                                stroke_b.line_to(point(x0 + half, y0 + tl));
                                if tl > px(0.5) {
                                    stroke_b.cubic_bezier_to(
                                        point(x0 + tl, y0 + half),
                                        point(x0 + half, y0 + tl * (1.0 - k)),
                                        point(x0 + tl * (1.0 - k), y0 + half),
                                    );
                                }
                                stroke_b.line_to(point(x1 - tr, y0 + half));
                            }
                            if tr > px(0.5) {
                                stroke_b.cubic_bezier_to(
                                    point(x1 - half, y0 + tr),
                                    point(x1 - tr * (1.0 - k), y0 + half),
                                    point(x1 - half, y0 + tr * (1.0 - k)),
                                );
                            }
                            stroke_b.line_to(point(x1 - half, y1 - fr));
                            if let Ok(path) = stroke_b.build() {
                                window.paint_path(path, border_paint);
                            }
                        },
                    )
                    .absolute()
                    .size_full(),
                )
            })
            .when(!is_browser_tab, |this| this.rounded(tab_style.radius))
            .when(!self.selected && !self.disabled, |this| {
                this.hover(|this| {
                    let s = this
                        .text_color(hover_style.fg)
                        .bg(hover_style.bg)
                        .border_l(hover_border_left)
                        .border_r(hover_style.borders.right)
                        .border_t(hover_style.borders.top)
                        .border_b(hover_style.borders.bottom)
                        .border_color(hover_style.border_color);
                    if is_browser_tab {
                        s.rounded_tl(top_left_radius)
                            .rounded_tr(top_right_radius)
                            .rounded_bl(px(0.))
                            .rounded_br(px(0.))
                    } else {
                        s.rounded(tab_style.radius)
                    }
                })
            })
            .when(self.selected && is_browser_tab && flare_r > px(0.5), |this| {
                this.when(!self.is_first_tab, |this| {
                    this.child(tab_flare_corner(true, flare_r, tab_style.bg, tab_style.border_color))
                })
                .when(self.draw_self_right_flare, |this| {
                    this.child(tab_flare_corner(false, flare_r, tab_style.bg, tab_style.border_color))
                })
            })
            .when_some(self.prefix, |this, prefix| this.child(prefix))
            .child(
                h_flex()
                    .flex_1()
                    .h(inner_height)
                    .line_height(relative(1.))
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .margins(inner_margins)
                    .flex_shrink_0()
                    .map(|this| match self.icon {
                        Some(icon) => {
                            this.w(inner_height * 1.25)
                                .child(icon.map(|this| match self.size {
                                    Size::XSmall => this.size_2p5(),
                                    Size::Small => this.size_3p5(),
                                    Size::Large => this.size_4(),
                                    _ => this.size_4(),
                                }))
                        }
                        None => this
                            .paddings(inner_paddings)
                            .map(|this| match self.label {
                                Some(label) => this.child(label),
                                None => this,
                            })
                            .children(self.children),
                    })
                    .bg(tab_style.inner_bg)
                    .rounded(tab_style.inner_radius)
                    .when(tab_style.shadow, |this| this.shadow_xs())
                    .hover(|this| {
                        this.bg(hover_style.inner_bg)
                            .rounded(hover_style.inner_radius)
                    }),
            )
            .when_some(self.suffix, |this, suffix| this.child(suffix))
            .when(!self.disabled, |this| {
                this.when_some(self.on_click.clone(), |this, on_click| {
                    this.on_click(move |event, window, cx| on_click(event, window, cx))
                })
            })
    }
}
