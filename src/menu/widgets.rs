//! Common choice controls used by the editor and settings pages.
use super::*;
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Select {
    pub id: &'static str,
    pub focus: usize,
}

#[derive(Component)]
pub(crate) struct Choice(pub usize);

impl Select {
    pub(super) fn navigate(&mut self, keys: &ButtonInput<KeyCode>, len: usize) {
        if len == 0 {
            return;
        }
        self.focus = if keys.just_pressed(KeyCode::ArrowDown) {
            (self.focus + 1) % len
        } else if keys.just_pressed(KeyCode::ArrowUp) {
            (self.focus + len - 1) % len
        } else if keys.just_pressed(KeyCode::Home) {
            0
        } else if keys.just_pressed(KeyCode::End) {
            len - 1
        } else {
            self.focus.min(len - 1)
        };
    }
}

impl Style<'_> {
    pub(super) fn switch(
        &self,
        parent: &mut ChildSpawnerCommands,
        label: &str,
        on: bool,
        action: Action,
        width: f32,
    ) {
        parent
            .spawn((
                Button,
                action,
                Accent(on),
                edge(on, false),
                BackgroundColor(paint(on, false)),
                BorderRadius::all(px(9)),
                Node {
                    width: px(width),
                    height: px(42),
                    border: UiRect::all(px(1)),
                    padding: UiRect::horizontal(px(14)),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
            ))
            .with_children(|q| {
                self.text(q, label, 17., CREAM);
                q.spawn((
                    Node {
                        width: px(44),
                        height: px(24),
                        padding: UiRect::all(px(3)),
                        justify_content: if on {
                            JustifyContent::End
                        } else {
                            JustifyContent::Start
                        },
                        ..default()
                    },
                    BorderRadius::MAX,
                    FocusPolicy::Pass,
                    BackgroundColor(if on { theme::FOCUS } else { theme::INSET }),
                ))
                .with_child((
                    crate::hud::square(18.),
                    BorderRadius::MAX,
                    BackgroundColor(if on { theme::INSET } else { theme::MUTED }),
                    FocusPolicy::Pass,
                ));
            });
    }

    pub(super) fn select(
        &self,
        p: &mut ChildSpawnerCommands,
        id: &'static str,
        entries: Vec<(String, Action)>,
        selected: usize,
        width: f32,
        upwards: bool,
    ) {
        let open = self.select.filter(|active| active.id == id);
        let Some((label, _)) = entries.get(selected).cloned() else {
            return;
        };
        let expanded = open.is_some();
        let mut field = p.spawn(Node {
            width: px(width),
            height: px(42),
            ..default()
        });
        if expanded {
            field.insert(GlobalZIndex(62));
        }
        field.with_children(|area| {
            area.spawn((
                Button,
                if expanded {
                    Action::Dismiss
                } else {
                    Action::Expand(Select {
                        id,
                        focus: selected,
                    })
                },
                Accent(expanded),
                edge(expanded, false),
                BackgroundColor(paint(expanded, false)),
                BorderRadius::all(px(9)),
                Node {
                    width: percent(100),
                    height: percent(100),
                    border: UiRect::all(px(1)),
                    padding: UiRect::horizontal(px(14)),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
            ))
            .with_children(|q| {
                self.text(q, label, 17., CREAM);
                let angle = std::f32::consts::FRAC_PI_2 * if expanded { -1. } else { 1. };
                q.spawn((
                    ImageNode::new(self.assets.load("ui/menu/next.png")),
                    crate::hud::square(16.),
                    UiTransform::from_rotation(Rot2::radians(angle)),
                    FocusPolicy::Pass,
                ));
            });
            let Some(active) = open else { return };
            area.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: if upwards { Val::Auto } else { px(46) },
                    bottom: if upwards { px(46) } else { Val::Auto },
                    width: percent(100),
                    padding: UiRect::all(px(5)),
                    border: UiRect::all(px(1)),
                    ..column(2.)
                },
                BackgroundColor(theme::INSET),
                BorderColor::all(theme::LINE),
                BorderRadius::all(px(10)),
                FocusPolicy::Block,
                BoxShadow::new(Color::BLACK.with_alpha(0.55), px(0), px(6), px(2), px(18)),
            ))
            .with_children(|list| {
                for (i, (label, action)) in entries.into_iter().enumerate() {
                    let focus = active.focus == i;
                    list.spawn((
                        Button,
                        action,
                        Choice(i),
                        Accent(focus),
                        edge(focus, false),
                        BackgroundColor(paint(focus, false)),
                        BorderRadius::all(px(6)),
                        Node {
                            width: percent(100),
                            height: px(31),
                            padding: UiRect::horizontal(px(9)),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row()
                        },
                    ))
                    .with_children(|item| {
                        self.text(
                            item,
                            label,
                            16.,
                            if i == selected { theme::FOCUS } else { CREAM },
                        );
                        if i == selected {
                            item.spawn((
                                crate::hud::square(7.),
                                BorderRadius::MAX,
                                BackgroundColor(theme::FOCUS),
                            ));
                        }
                    });
                }
            });
        });
    }
}

/// A click outside the list belongs to the popup, even over Delete or Apply.
pub(super) fn backdrop(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Button,
        Action::Dismiss,
        Accent(false),
        GlobalZIndex(60),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BorderColor::default(),
        BackgroundColor(Color::BLACK.with_alpha(0.18)),
        FocusPolicy::Block,
    ));
}

#[test]
fn list_navigation_wraps_and_handles_a_shorter_list() {
    let mut list = Select {
        id: "graphics.mode",
        focus: 0,
    };
    let mut input = ButtonInput::default();
    input.press(KeyCode::ArrowUp);
    list.navigate(&input, 4);
    assert_eq!(list.focus, 3);
    input.clear();
    list.navigate(&input, 2);
    assert_eq!(list.focus, 1);
    input.press(KeyCode::ArrowDown);
    list.navigate(&input, 2);
    assert_eq!(list.focus, 0);
}

/// Store a field ID during a drag because changing a value rebuilds the menu.
#[derive(Component)]
pub(crate) struct Slider {
    pub id: &'static str,
    pub value: i32,
    pub range: [i32; 3],
    pub action: fn(i32) -> Action,
}

impl Slider {
    pub fn drag(&self, x: f32) -> Option<Action> {
        let [lo, hi, step] = self.range;
        let snapped =
            lo + ((x + 0.5).clamp(0., 1.) * ((hi - lo) / step) as f32).round() as i32 * step;
        (snapped != self.value).then(|| (self.action)(snapped - self.value))
    }

    pub fn track(self, p: &mut ChildSpawnerCommands) {
        let [lo, hi, _] = self.range;
        let ratio = (self.value - lo) as f32 / (hi - lo) as f32;
        p.spawn((
            self,
            Button,
            bevy::ui::RelativeCursorPosition::default(),
            Node {
                width: px(212),
                height: px(44),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|slot| {
            slot.spawn((
                Node {
                    width: percent(100),
                    height: px(7),
                    ..default()
                },
                BorderRadius::MAX,
                BackgroundColor(theme::INSET),
            ))
            .with_child((
                Node {
                    width: percent(ratio * 100.),
                    height: percent(100),
                    ..default()
                },
                BorderRadius::MAX,
                BackgroundColor(theme::FOCUS),
            ));
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(ratio * 100.),
                    margin: UiRect::left(px(-9)),
                    border: UiRect::all(px(3)),
                    ..crate::hud::square(18.)
                },
                BorderRadius::MAX,
                BorderColor::all(theme::FOCUS),
                BackgroundColor(CREAM),
                BoxShadow::new(Color::BLACK.with_alpha(0.35), px(0), px(2), px(1), px(3)),
            ));
        });
    }
}
#[test]
fn slider_clamps_and_snaps_to_steps() {
    let slider = Slider {
        id: "graphics.fov",
        value: 70,
        range: [40, 100, 5],
        action: Action::Fov,
    };
    assert!(matches!(slider.drag(-2.), Some(Action::Fov(-30))));
    assert!(slider.drag(0.037).is_none());
    assert!(matches!(slider.drag(0.05), Some(Action::Fov(5))));
    assert!(matches!(slider.drag(1.), Some(Action::Fov(30))));
}
