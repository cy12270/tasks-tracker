use iced::widget::{button, checkbox, container, rule, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector, font};

pub const BG_CANVAS: Color = Color::from_rgb(0.980, 0.980, 0.973); // #FAFAF8
pub const BG_CARD: Color = Color::WHITE; // #FFFFFF
pub const BORDER_CARD: Color = Color::from_rgb(0.925, 0.922, 0.906); // #ECEBE7
pub const DIVIDER: Color = Color::from_rgb(0.949, 0.945, 0.929); // #F2F1ED

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.122, 0.122, 0.114); // #1F1F1D
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.420, 0.420, 0.400); // #6B6B66
pub const TEXT_DONE: Color = Color::from_rgb(0.580, 0.576, 0.553); // #94938D
pub const TEXT_FAINT: Color = Color::from_rgb(0.730, 0.725, 0.706); // #BAB9B4

pub const CHECKBOX_BORDER: Color = Color::from_rgb(0.561, 0.557, 0.533); // #8F8E88
pub const ACCENT_FOCUS: Color = Color::from_rgb(0.231, 0.435, 0.878); // #3B6FE0

pub const TAG_URGENT_BG: Color = Color::from_rgb(0.992, 0.925, 0.910); // #FDECE8
pub const TAG_URGENT_FG: Color = Color::from_rgb(0.706, 0.224, 0.122); // #B4391F

pub const TAG_REVIEW_BG: Color = Color::from_rgb(0.918, 0.941, 0.992); // #EAF0FD
pub const TAG_REVIEW_FG: Color = Color::from_rgb(0.184, 0.333, 0.710); // #2F55B5

pub const ROW_HOVER: Color = Color::from_rgb(0.984, 0.984, 0.976); // subtle hover
pub const PILL_BAR_BG: Color = Color::from_rgb(0.945, 0.942, 0.929); // #F1F0ED

pub fn font_bold() -> Font {
    Font {
        weight: font::Weight::Bold,
        ..Font::DEFAULT
    }
}

pub fn font_semibold() -> Font {
    Font {
        weight: font::Weight::Semibold,
        ..Font::DEFAULT
    }
}

pub fn font_medium() -> Font {
    Font {
        weight: font::Weight::Medium,
        ..Font::DEFAULT
    }
}

pub const AVATAR_PALETTES: [(Color, Color); 6] = [
    (
        Color::from_rgb(0.863, 0.910, 1.000), // #DCE8FF
        Color::from_rgb(0.153, 0.275, 0.565), // #274690
    ),
    (
        Color::from_rgb(0.988, 0.894, 0.925), // #FCE4EC
        Color::from_rgb(0.612, 0.165, 0.357), // #9C2A5B
    ),
    (
        Color::from_rgb(0.882, 0.953, 0.894), // #E1F3E4
        Color::from_rgb(0.145, 0.412, 0.227), // #25693A
    ),
    (
        Color::from_rgb(1.000, 0.941, 0.839), // #FFF0D6
        Color::from_rgb(0.541, 0.353, 0.000), // #8A5A00
    ),
    (
        Color::from_rgb(0.929, 0.914, 0.996), // #EDE9FE
        Color::from_rgb(0.357, 0.129, 0.714), // #5B21B6
    ),
    (
        Color::from_rgb(0.800, 0.984, 0.945), // #CCFBF1
        Color::from_rgb(0.067, 0.369, 0.349), // #115E59
    ),
];

pub fn avatar_colors(color_index: usize) -> (Color, Color) {
    AVATAR_PALETTES[color_index % AVATAR_PALETTES.len()]
}

pub fn canvas_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CANVAS)),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CARD)),
        text_color: Some(TEXT_PRIMARY),
        border: Border {
            color: BORDER_CARD,
            width: 1.0,
            radius: 20.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.122, 0.122, 0.114, 0.03),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
        ..Default::default()
    }
}

pub fn avatar_style(color_index: usize) -> impl Fn(&Theme) -> container::Style {
    let (bg, fg) = avatar_colors(color_index);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border {
            radius: 18.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn swatch_button_style(
    color_index: usize,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let (bg, fg) = avatar_colors(color_index);
    move |_theme: &Theme, _status: button::Status| button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: if selected { fg } else { Color::TRANSPARENT },
            width: if selected { 2.0 } else { 0.0 },
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => PILL_BAR_BG,
        button::Status::Pressed => BORDER_CARD,
        _ => BG_CARD,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: TEXT_PRIMARY,
        border: Border {
            color: BORDER_CARD,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn divider_style(_theme: &Theme) -> rule::Style {
    rule::Style {
        color: DIVIDER,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub fn urgent_pill_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TAG_URGENT_BG)),
        text_color: Some(TAG_URGENT_FG),
        border: Border {
            radius: 999.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn review_pill_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(TAG_REVIEW_BG)),
        text_color: Some(TAG_REVIEW_FG),
        border: Border {
            radius: 999.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn filter_bar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(PILL_BAR_BG)),
        border: Border {
            radius: 12.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn filter_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        if active {
            button::Style {
                background: Some(Background::Color(BG_CARD)),
                text_color: TEXT_PRIMARY,
                border: Border {
                    color: BORDER_CARD,
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.04),
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 3.0,
                },
                snap: true,
            }
        } else {
            let bg = match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.45))),
                _ => None,
            };
            button::Style {
                background: bg,
                text_color: TEXT_SECONDARY,
                border: Border {
                    radius: 9.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }
    }
}

pub fn task_row_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(ROW_HOVER)),
        button::Status::Pressed => Some(Background::Color(DIVIDER)),
        _ => None,
    };
    button::Style {
        background,
        text_color: TEXT_PRIMARY,
        border: Border {
            radius: 10.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn task_checkbox_style(_theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    match status {
        checkbox::Status::Active { is_checked } | checkbox::Status::Hovered { is_checked } => {
            if is_checked {
                checkbox::Style {
                    background: Background::Color(TEXT_PRIMARY),
                    icon_color: Color::WHITE,
                    border: Border {
                        color: TEXT_PRIMARY,
                        width: 1.5,
                        radius: 7.0.into(),
                    },
                    text_color: Some(TEXT_DONE),
                }
            } else {
                let border_color = match status {
                    checkbox::Status::Hovered { .. } => TEXT_PRIMARY,
                    _ => CHECKBOX_BORDER,
                };
                checkbox::Style {
                    background: Background::Color(Color::WHITE),
                    icon_color: Color::WHITE,
                    border: Border {
                        color: border_color,
                        width: 1.5,
                        radius: 7.0.into(),
                    },
                    text_color: Some(TEXT_PRIMARY),
                }
            }
        }
        checkbox::Status::Disabled { is_checked } => checkbox::Style {
            background: Background::Color(if is_checked { TEXT_SECONDARY } else { BG_CANVAS }),
            icon_color: Color::WHITE,
            border: Border {
                color: BORDER_CARD,
                width: 1.5,
                radius: 7.0.into(),
            },
            text_color: Some(TEXT_DONE),
        },
    }
}

pub fn icon_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(PILL_BAR_BG)),
            text_color: TEXT_PRIMARY,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(BORDER_CARD)),
            text_color: TEXT_PRIMARY,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        },
        _ => button::Style {
            background: None,
            text_color: TEXT_SECONDARY,
            border: Border {
                radius: 8.0.into(),
                ..Default::default()
            },
            ..Default::default()
        },
    }
}

pub fn delete_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(TAG_URGENT_BG)),
            text_color: TAG_URGENT_FG,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        },
        _ => button::Style {
            background: None,
            text_color: TEXT_FAINT,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        },
    }
}

pub fn primary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.200, 0.200, 0.188),
        button::Status::Pressed => Color::from_rgb(0.080, 0.080, 0.075),
        _ => TEXT_PRIMARY,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: Color::WHITE,
        border: Border {
            radius: 9.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn tag_chip_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        if active {
            button::Style {
                background: Some(Background::Color(TEXT_PRIMARY)),
                text_color: Color::WHITE,
                border: Border {
                    radius: 999.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        } else {
            let bg = match status {
                button::Status::Hovered => BORDER_CARD,
                _ => PILL_BAR_BG,
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: TEXT_SECONDARY,
                border: Border {
                    radius: 999.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }
    }
}

pub fn draft_input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => ACCENT_FOCUS,
        text_input::Status::Hovered => CHECKBOX_BORDER,
        _ => BORDER_CARD,
    };
    text_input::Style {
        background: Background::Color(BG_CANVAS),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 9.0.into(),
        },
        icon: TEXT_SECONDARY,
        placeholder: TEXT_FAINT,
        value: TEXT_PRIMARY,
        selection: Color::from_rgba(0.231, 0.435, 0.878, 0.2),
    }
}

pub fn status_banner_style(is_error: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| {
        let (bg, fg) = if is_error {
            (TAG_URGENT_BG, TAG_URGENT_FG)
        } else {
            (
                Color::from_rgb(0.882, 0.953, 0.894), // #E1F3E4
                Color::from_rgb(0.145, 0.412, 0.227), // #25693A
            )
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(fg),
            border: Border {
                radius: 12.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}
