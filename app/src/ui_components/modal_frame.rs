//! # The one modal contract
//!
//! Single source of truth for modal/dialog **chrome**: the scrim behind every
//! modal, the geometry band (radius / width / padding / title typography) and
//! the reusable frame builders (card, centered overlay, header row, close ✕).
//!
//! Before this module the app carried four parallel modal stacks with divergent
//! chrome — three different scrims (`ColorU(0,0,0,179)`, `ColorU(18,18,18,128)`,
//! a blurred overlay), two radii (8 vs 10) and four widths (420 / 440 / 460 /
//! 480). The cockpit's Spawn-Karte and Attention-Inbox each hand-rolled their
//! own overlay, header and close button; the tab-config modals rebuilt a header
//! inside the generic `Modal<T>` shell. That is exactly the fragmentation the RC
//! master plan (WS1) closes: **one** scrim, **one** radius, **one** width band,
//! **one** header/close/footer grammar — defined here and consumed everywhere.
//!
//! Pure presentation: these helpers build styled elements only. Each modal keeps
//! its own state and dispatches its own actions; the frame just gives them the
//! identical premium shell.

use pathfinder_color::ColorU;
use pathfinder_geometry::vector::vec2f;
use warpui::elements::{
    Align, Border, ChildAnchor, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment,
    Dismiss, DropShadow, Element, Flex, MainAxisAlignment, MainAxisSize, OffsetPositioning,
    ParentAnchor, ParentElement, ParentOffsetBounds, Radius, Shrinkable, Stack, Text,
};
use warpui::fonts::{Properties, Weight};
use warpui::keymap::{ContextPredicate, FixedBinding};
use warpui::{Action, AppContext, SingletonEntity};

use crate::appearance::Appearance;
use crate::ui_components::icons::Icon;
use crate::view_components::action_button::{
    ActionButton, ButtonSize, DangerPrimaryTheme, NakedTheme, PaneHeaderTheme, PrimaryTheme,
};

/// The one corner radius for every modal card. Unified from the old split
/// (`Modal`/`Dialog` = 8, cockpit = 10) to the premium cockpit value.
pub const MODAL_RADIUS: f32 = 10.0;

/// Standard modal width — dialogs, confirmations, tab-config modals.
pub const MODAL_WIDTH_STANDARD: f32 = 440.0;

/// Wide modal width — the content-rich cockpit modals (Spawn-Karte, inbox).
pub const MODAL_WIDTH_WIDE: f32 = 480.0;

/// Uniform interior padding of a modal card.
pub const MODAL_PADDING: f32 = 24.0;

/// Gap between the footer buttons.
pub const MODAL_FOOTER_SPACING: f32 = 8.0;

/// What the confirming footer button does; a destructive action carries the
/// danger style, every other one the primary style.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfirmKind {
    Default,
    Destructive,
}

/// Title size in a modal header (unified from spawn 20 / inbox 16).
pub const MODAL_TITLE_SIZE: f32 = 18.0;

/// Subtitle size in a modal header.
pub const MODAL_SUBTITLE_SIZE: f32 = 12.0;

/// The **one** scrim behind every modal — a calm dark veil, identical whether it
/// sits behind a cockpit modal, a `Modal<T>` or a `Dialog`. The single source;
/// `cockpit::style::modal_scrim` re-exports this.
pub fn modal_scrim() -> ColorU {
    ColorU::new(18, 18, 18, 128)
}

/// Shared backdrop policy for every modal that can hold unsaved input. A
/// backdrop click is absorbed, never translated into a close action.
pub fn unsaved_input_dismiss_action<A>() -> Option<A> {
    None
}

/// The one modal close ✕ — an [`ActionButton`] with [`Icon::X`], small, that
/// dispatches `action` on click. Each modal adds this as a child view (so it
/// carries the caller's dispatch) and places it via [`modal_header`], giving
/// every modal the identical corner ✕.
pub fn close_button<A: Action + Clone + 'static>(action: A) -> ActionButton {
    ActionButton::new("", PaneHeaderTheme)
        .with_icon(Icon::X)
        .with_size(ButtonSize::Small)
        .on_click(move |ctx| ctx.dispatch_typed_action(action.clone()))
}

/// The one footer Cancel button: quiet, so the confirming action carries the
/// weight.
pub fn cancel_button<A: Action + Clone + 'static>(
    label: impl Into<std::borrow::Cow<'static, str>>,
    action: A,
) -> ActionButton {
    ActionButton::new(label, NakedTheme)
        .on_click(move |ctx| ctx.dispatch_typed_action(action.clone()))
}

/// The one confirming footer button, styled by [`ConfirmKind`].
pub fn confirm_button<A: Action + Clone + 'static>(
    label: impl Into<std::borrow::Cow<'static, str>>,
    kind: ConfirmKind,
    action: A,
) -> ActionButton {
    let button = match kind {
        ConfirmKind::Default => ActionButton::new(label, PrimaryTheme),
        ConfirmKind::Destructive => ActionButton::new(label, DangerPrimaryTheme),
    };
    button.on_click(move |ctx| ctx.dispatch_typed_action(action.clone()))
}

/// The one modal footer: right-aligned, Cancel first, the confirming action
/// last, so the confirming button always sits in the same corner.
pub fn modal_footer(cancel: Box<dyn Element>, confirm: Box<dyn Element>) -> Box<dyn Element> {
    Flex::row()
        .with_main_axis_alignment(MainAxisAlignment::End)
        .with_spacing(MODAL_FOOTER_SPACING)
        .with_child(cancel)
        .with_child(confirm)
        .finish()
}

/// [`modal_footer`] with an extra control on the left, e.g. an option the
/// confirmation applies.
pub fn modal_footer_with_leading(
    leading: Box<dyn Element>,
    cancel: Box<dyn Element>,
    confirm: Box<dyn Element>,
) -> Box<dyn Element> {
    Flex::row()
        .with_cross_axis_alignment(CrossAxisAlignment::Center)
        .with_main_axis_size(MainAxisSize::Max)
        .with_child(Shrinkable::new(1.0, leading).finish())
        .with_child(modal_footer(cancel, confirm))
        .finish()
}

/// The key contract of a confirmation modal: Escape cancels, Enter confirms.
/// `context` must hold only while the confirmation is open.
pub fn confirmation_bindings<A: Action + Clone>(
    cancel: A,
    confirm: A,
    context: ContextPredicate,
) -> [FixedBinding; 2] {
    [
        FixedBinding::new("escape", cancel, context.clone()),
        FixedBinding::new("enter", confirm, context),
    ]
}

/// Body copy of a confirmation modal: wrapping UI text in the muted tone.
pub fn modal_body_text(text: impl Into<String>, appearance: &Appearance) -> Box<dyn Element> {
    let theme = appearance.theme();
    Text::new(
        text.into(),
        appearance.ui_font_family(),
        appearance.ui_font_body(),
    )
    .with_color(theme.sub_text_color(theme.background()).into_solid())
    .finish()
}

/// The card of a confirmation modal: header with the caller's ✕, `body`,
/// then the [`modal_footer`], at the standard width. For a modal that is not
/// itself an overlay, e.g. one placed by its host.
pub fn confirmation_card(
    title: impl Into<String>,
    body: Box<dyn Element>,
    close: Box<dyn Element>,
    footer: Box<dyn Element>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let content = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_main_axis_size(MainAxisSize::Min)
        .with_child(
            Container::new(modal_header(title, None, close, appearance))
                .with_margin_bottom(16.)
                .finish(),
        )
        .with_child(body)
        .with_child(Container::new(footer).with_margin_top(20.).finish())
        .finish();
    modal_card(content, MODAL_WIDTH_STANDARD, appearance)
}

/// The one confirmation modal: a [`confirmation_card`] centered behind the
/// scrim. It holds no input, so a backdrop click runs `cancel`.
pub fn confirmation_modal<A: Action + Clone + 'static>(
    title: impl Into<String>,
    body: Box<dyn Element>,
    close: Box<dyn Element>,
    footer: Box<dyn Element>,
    cancel: A,
    app: &AppContext,
) -> Box<dyn Element> {
    let card = confirmation_card(title, body, close, footer, Appearance::as_ref(app));
    modal_overlay(card, Some(cancel), app)
}

/// The one modal header: `title` (+ optional `subtitle`) resting on the left, a
/// close ✕ pinned right. `close` is the caller's ✕ element (built from
/// [`close_button`] and rendered as a `ChildView`) so the header owns the layout
/// while the caller owns the dispatch.
pub fn modal_header(
    title: impl Into<String>,
    subtitle: Option<String>,
    close: Box<dyn Element>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let family = appearance.ui_font_family();
    let theme = appearance.theme();
    let main = theme.main_text_color(theme.background()).into_solid();
    let muted = theme.sub_text_color(theme.background()).into_solid();

    let mut text_col = Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_spacing(2.)
        .with_child(
            Text::new(title.into(), family, MODAL_TITLE_SIZE)
                .with_color(main)
                .with_style(Properties::default().weight(Weight::Semibold))
                .finish(),
        );
    if let Some(sub) = subtitle {
        // `Text::new` (soft-wrapping) rather than `new_inline`: subtitles can be a
        // full sentence (e.g. the session-config intro) and must wrap beside the
        // ✕ instead of clipping.
        text_col.add_child(
            Text::new(sub, family, MODAL_SUBTITLE_SIZE)
                .with_color(muted)
                .finish(),
        );
    }

    Flex::row()
        .with_main_axis_size(MainAxisSize::Max)
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_child(Shrinkable::new(1.0, text_col.finish()).finish())
        .with_child(close)
        .finish()
}

/// Wrap `body` in the standard modal **card**: uniform padding, themed
/// background, the one corner radius, a hairline border and a drop shadow, sized
/// to `width`. The single card surface behind every migrated modal.
pub fn modal_card(body: Box<dyn Element>, width: f32, appearance: &Appearance) -> Box<dyn Element> {
    let theme = appearance.theme();
    ConstrainedBox::new(
        Container::new(body)
            .with_uniform_padding(MODAL_PADDING)
            .with_background(theme.background())
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(MODAL_RADIUS)))
            .with_border(Border::all(1.).with_border_fill(theme.outline()))
            .with_drop_shadow(DropShadow::default())
            .finish(),
    )
    .with_width(width)
    .finish()
}

/// Center `card` on screen behind the one modal [`modal_scrim`]. When
/// `dismiss_on_click` is `Some(action)`, a click on the scrim (outside the card)
/// dispatches it — the single backdrop-dismiss policy. Read-only modals pass the
/// close action; modals holding unsaved input pass `None` so a stray click can
/// never discard their state.
pub fn modal_overlay<A: Action + Clone + 'static>(
    card: Box<dyn Element>,
    dismiss_on_click: Option<A>,
    app: &AppContext,
) -> Box<dyn Element> {
    // Always wrap the card in a `Dismiss` that blocks interaction with the
    // workspace behind the modal (a stray backdrop click must never reach a
    // control underneath the open modal). Whether that click also *dismisses* is
    // the policy knob: read-only modals dispatch their close action; modals with
    // unsaved input absorb the click and do nothing.
    let dismiss = Dismiss::new(card).prevent_interaction_with_other_elements();
    let inner = match dismiss_on_click {
        Some(action) => dismiss
            .on_dismiss(move |ctx, _app| ctx.dispatch_typed_action(action.clone()))
            .finish(),
        None => dismiss.on_dismiss(|_ctx, _app| {}).finish(),
    };

    // Stack so the card can read its bounds (keeps it clear of the window's
    // traffic lights), then center it and lay the scrim behind everything.
    let mut stack = Stack::new();
    stack.add_positioned_child(
        inner,
        OffsetPositioning::offset_from_parent(
            vec2f(0., 0.),
            ParentOffsetBounds::WindowByPosition,
            ParentAnchor::Center,
            ChildAnchor::Center,
        ),
    );

    Container::new(Align::new(stack.finish()).finish())
        .with_background_color(modal_scrim())
        .with_corner_radius(app.windows().window_corner_radius())
        .finish()
}
