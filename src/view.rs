use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    Column, Row, button, checkbox, column, container, responsive, row, rule, scrollable, space, text,
    text_input,
};
use iced::{Element, Length, Padding};

use team_tasks::datetime;
use team_tasks::model::{DraftTagKind, Filter, Member, NewTaskDraft, TaskItem, TaskTag};
use crate::theme;

#[derive(Debug, Clone)]
pub struct StatusNotice {
    pub message: String,
    pub is_error: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    ToggleAddMember,
    MemberNameChanged(String),
    MemberColorSelected(usize),
    SubmitAddMember,
    DeleteMember(u64),
    ToggleTask(u64),
    DeleteTask(u64),
    SetFilter(Filter),
    OpenAddTask(u64),
    CancelAddTask,
    DraftTitleChanged(String),
    DraftTagSelected(DraftTagKind),
    DraftDateTimeChanged(String),
    SubmitAddTask,
    ImportJson,
    ExportJson,
    ReloadFromDisk,
    DismissNotice,
}

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    members: &'a [Member],
    tasks: &'a [TaskItem],
    filter: Filter,
    draft: Option<&'a NewTaskDraft>,
    adding_member: bool,
    member_name_input: &'a str,
    member_color_index: usize,
    notice: Option<&'a StatusNotice>,
) -> Element<'a, Message> {
    let open_count = tasks.iter().filter(|t| !t.done).count();
    let done_count = tasks.iter().filter(|t| t.done).count();

    let body = responsive(move |size| {
        let header = build_header(
            members.len(),
            open_count,
            done_count,
            filter,
            adding_member,
        );

        let mut content = Column::new()
            .spacing(20)
            .max_width(1040)
            .width(Length::Fill)
            .push(header);

        if let Some(n) = notice {
            content = content.push(status_banner(n));
        }

        if members.is_empty() {
            content = content.push(empty_state_card(member_name_input, member_color_index));
        } else {
            if adding_member {
                content = content.push(add_member_bar(member_name_input, member_color_index));
            }

            let two_columns = size.width >= 760.0;
            let grid: Element<'_, Message> = if two_columns {
                let mut rows_col = Column::new().spacing(18);
                for pair in members.chunks(2) {
                    let mut r = Row::new().spacing(18);
                    r = r.push(
                        container(member_card(&pair[0], tasks, filter, draft)).width(Length::Fill),
                    );
                    if let Some(second) = pair.get(1) {
                        r = r.push(
                            container(member_card(second, tasks, filter, draft))
                                .width(Length::Fill),
                        );
                    } else {
                        r = r.push(container(space::horizontal()).width(Length::Fill));
                    }
                    rows_col = rows_col.push(r);
                }
                rows_col.into()
            } else {
                let mut stack = Column::new().spacing(14);
                for member in members {
                    stack = stack.push(member_card(member, tasks, filter, draft));
                }
                stack.into()
            };

            content = content.push(grid);
        }

        let centered = container(content)
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .padding(Padding {
                top: 32.0,
                right: 28.0,
                bottom: 36.0,
                left: 28.0,
            });

        scrollable(centered)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    });

    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::canvas_style)
        .into()
}

fn status_banner<'a>(notice: &'a StatusNotice) -> Element<'a, Message> {
    let dismiss = button(text("×").size(14))
        .padding([2, 7])
        .style(theme::icon_button_style)
        .on_press(Message::DismissNotice);

    container(
        row![
            text(&notice.message)
                .size(13)
                .font(theme::font_medium()),
            space::horizontal(),
            dismiss
        ]
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .padding([10, 14])
    .style(theme::status_banner_style(notice.is_error))
    .into()
}

fn build_header<'a>(
    member_count: usize,
    open_count: usize,
    done_count: usize,
    filter: Filter,
    adding_member: bool,
) -> Element<'a, Message> {
    let title = text("Team tasks")
        .size(28)
        .font(theme::font_bold())
        .color(theme::TEXT_PRIMARY);

    let subtitle_str = if member_count == 0 {
        "Add team members or import a JSON file to begin".to_string()
    } else {
        let member_word = if member_count == 1 {
            "member"
        } else {
            "members"
        };
        format!("{member_count} {member_word} · {open_count} open · {done_count} done")
    };

    let subtitle = text(subtitle_str).size(14).color(theme::TEXT_SECONDARY);
    let title_block = column![title, subtitle].spacing(4);

    let import_btn = button(text("Import").size(13).font(theme::font_medium()))
        .padding([8, 12])
        .style(theme::secondary_button_style)
        .on_press(Message::ImportJson);

    let mut header_row = Row::new()
        .align_y(Vertical::Center)
        .spacing(8)
        .push(title_block)
        .push(space::horizontal());

    if member_count > 0 {
        let filter_bar = container(
            row![
                filter_pill("All", Filter::All, filter),
                filter_pill("Open", Filter::Open, filter),
                filter_pill("Done", Filter::Done, filter),
            ]
            .spacing(4),
        )
        .padding(4)
        .style(theme::filter_bar_style);

        let export_btn = button(text("Export").size(13).font(theme::font_medium()))
            .padding([8, 12])
            .style(theme::secondary_button_style)
            .on_press(Message::ExportJson);

        let add_member_btn = button(
            text(if adding_member { "Close" } else { "+ Member" })
                .size(13)
                .font(theme::font_medium()),
        )
        .padding([8, 14])
        .style(theme::primary_button_style)
        .on_press(Message::ToggleAddMember);

        header_row = header_row
            .push(filter_bar)
            .push(import_btn)
            .push(export_btn)
            .push(add_member_btn);
    } else {
        header_row = header_row.push(import_btn);
    }

    container(header_row)
        .padding(Padding {
            top: 0.0,
            right: 4.0,
            bottom: 0.0,
            left: 4.0,
        })
        .into()
}

fn empty_state_card<'a>(
    member_name_input: &'a str,
    member_color_index: usize,
) -> Element<'a, Message> {
    let heading = text("Add your first team member")
        .size(18)
        .font(theme::font_semibold())
        .color(theme::TEXT_PRIMARY);

    let hint = text(
        "Create a block for each teammate, or click Import above to load an existing JSON file.",
    )
    .size(14)
    .color(theme::TEXT_SECONDARY);

    let form = member_input_row(member_name_input, member_color_index, false);

    let card = container(column![heading, hint, form].spacing(14))
        .max_width(560)
        .width(Length::Fill)
        .padding([26, 26])
        .style(theme::card_style);

    container(card)
        .width(Length::Fill)
        .align_x(Horizontal::Center)
        .padding(Padding {
            top: 36.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .into()
}

fn add_member_bar<'a>(
    member_name_input: &'a str,
    member_color_index: usize,
) -> Element<'a, Message> {
    let label = text("New team member")
        .size(14)
        .font(theme::font_semibold())
        .color(theme::TEXT_PRIMARY);

    let form = member_input_row(member_name_input, member_color_index, true);

    container(column![label, form].spacing(10))
        .width(Length::Fill)
        .padding([16, 18])
        .style(theme::card_style)
        .into()
}

fn member_input_row<'a>(
    member_name_input: &'a str,
    member_color_index: usize,
    show_cancel: bool,
) -> Element<'a, Message> {
    let preview_initial = member_name_input
        .trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "+".to_string());

    let preview_avatar = container(
        text(preview_initial)
            .size(14)
            .font(theme::font_semibold()),
    )
    .width(36)
    .height(36)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(theme::avatar_style(member_color_index));

    let name_input = text_input("Member name (e.g. Alex)", member_name_input)
        .on_input(Message::MemberNameChanged)
        .on_submit(Message::SubmitAddMember)
        .padding([9, 12])
        .size(14)
        .style(theme::draft_input_style);

    let mut swatches = Row::new().spacing(6).align_y(Vertical::Center);
    for idx in 0..theme::AVATAR_PALETTES.len() {
        let selected = idx == member_color_index % theme::AVATAR_PALETTES.len();
        swatches = swatches.push(
            button(text(if selected { "•" } else { "" }).size(14))
                .width(24)
                .height(24)
                .padding(0)
                .style(theme::swatch_button_style(idx, selected))
                .on_press(Message::MemberColorSelected(idx)),
        );
    }

    let submit_btn = button(text("Add member").size(13).font(theme::font_medium()))
        .padding([9, 16])
        .style(theme::primary_button_style)
        .on_press(Message::SubmitAddMember);

    let mut top = Row::new()
        .spacing(12)
        .align_y(Vertical::Center)
        .push(preview_avatar)
        .push(name_input)
        .push(submit_btn);

    if show_cancel {
        let cancel_btn = button(text("Cancel").size(13))
            .padding([9, 12])
            .style(theme::icon_button_style)
            .on_press(Message::ToggleAddMember);
        top = top.push(cancel_btn);
    }

    let badge_row = row![
        text("Badge color").size(12).color(theme::TEXT_SECONDARY),
        swatches
    ]
    .spacing(10)
    .align_y(Vertical::Center);

    column![top, badge_row].spacing(10).into()
}

fn filter_pill<'a>(label: &'a str, target: Filter, current: Filter) -> Element<'a, Message> {
    let active = target == current;
    button(
        text(label)
            .size(13)
            .font(if active {
                theme::font_semibold()
            } else {
                theme::font_medium()
            }),
    )
    .padding([6, 14])
    .style(theme::filter_button_style(active))
    .on_press(Message::SetFilter(target))
    .into()
}

fn member_card<'a>(
    member: &'a Member,
    tasks: &'a [TaskItem],
    filter: Filter,
    draft: Option<&'a NewTaskDraft>,
) -> Element<'a, Message> {
    let member_id = member.id;
    let member_open = tasks
        .iter()
        .filter(|t| t.member_id == member_id && !t.done)
        .count();

    let visible_tasks: Vec<&TaskItem> = tasks
        .iter()
        .filter(|t| t.member_id == member_id)
        .filter(|t| match filter {
            Filter::All => true,
            Filter::Open => !t.done,
            Filter::Done => t.done,
        })
        .collect();

    let avatar = container(
        text(member.initial())
            .size(14)
            .font(theme::font_semibold()),
    )
    .width(36)
    .height(36)
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .style(theme::avatar_style(member.color_index));

    let name = text(&member.name)
        .size(16)
        .font(theme::font_semibold())
        .color(theme::TEXT_PRIMARY);

    let count_label = text(format!("{member_open} open"))
        .size(13)
        .color(theme::TEXT_SECONDARY);

    let is_adding_here = draft.is_some_and(|d| d.member_id == member_id);

    let add_btn = button(
        text(if is_adding_here { "–" } else { "+" })
            .size(16)
            .font(theme::font_medium()),
    )
    .padding([3, 9])
    .style(theme::icon_button_style)
    .on_press(if is_adding_here {
        Message::CancelAddTask
    } else {
        Message::OpenAddTask(member_id)
    });

    let remove_member_btn = button(text("×").size(14))
        .padding([4, 7])
        .style(theme::delete_button_style)
        .on_press(Message::DeleteMember(member_id));

    let card_header = row![
        avatar,
        name,
        space::horizontal(),
        count_label,
        add_btn,
        remove_member_btn
    ]
    .spacing(10)
    .align_y(Vertical::Center)
    .padding(Padding {
        top: 2.0,
        right: 0.0,
        bottom: 12.0,
        left: 0.0,
    });

    let mut card_col = Column::new().push(card_header);

    if visible_tasks.is_empty() && !is_adding_here {
        let empty_prompt: Element<'_, Message> = if filter == Filter::Done {
            container(
                text("No completed tasks yet")
                    .size(13)
                    .color(theme::TEXT_FAINT),
            )
            .padding([14, 4])
            .into()
        } else {
            button(
                text("+ Add a task")
                    .size(14)
                    .color(theme::TEXT_SECONDARY),
            )
            .width(Length::Fill)
            .padding([12, 6])
            .style(theme::task_row_button_style)
            .on_press(Message::OpenAddTask(member_id))
            .into()
        };

        card_col = card_col
            .push(rule::horizontal(1).style(theme::divider_style))
            .push(empty_prompt);
    } else {
        for task in visible_tasks {
            card_col = card_col
                .push(rule::horizontal(1).style(theme::divider_style))
                .push(task_row(task));
        }
    }

    if let Some(d) = draft.filter(|d| d.member_id == member_id) {
        card_col = card_col
            .push(rule::horizontal(1).style(theme::divider_style))
            .push(inline_add_form(d));
    }

    container(card_col)
        .width(Length::Fill)
        .padding(Padding {
            top: 16.0,
            right: 18.0,
            bottom: 10.0,
            left: 18.0,
        })
        .style(theme::card_style)
        .into()
}

fn task_row<'a>(task: &'a TaskItem) -> Element<'a, Message> {
    let id = task.id;
    let done = task.done;

    let cb = checkbox(done)
        .size(21)
        .style(theme::task_checkbox_style)
        .on_toggle(move |_| Message::ToggleTask(id));

    let title_text = text(&task.title)
        .size(15)
        .color(if done {
            theme::TEXT_DONE
        } else {
            theme::TEXT_PRIMARY
        })
        .width(Length::Fill);

    let mut main_row = Row::new()
        .spacing(12)
        .align_y(Vertical::Center)
        .push(cb)
        .push(title_text);

    if let Some(tag_el) = render_tag(&task.tag) {
        main_row = main_row.push(tag_el);
    }

    let clickable = button(main_row)
        .width(Length::Fill)
        .padding([10, 6])
        .style(theme::task_row_button_style)
        .on_press(Message::ToggleTask(id));

    let delete_btn = button(text("×").size(14))
        .padding([4, 7])
        .style(theme::delete_button_style)
        .on_press(Message::DeleteTask(id));

    row![clickable, delete_btn]
        .spacing(4)
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 2.0,
            right: 0.0,
            bottom: 2.0,
            left: 0.0,
        })
        .into()
}

fn render_tag<'a>(tag: &'a TaskTag) -> Option<Element<'a, Message>> {
    match tag {
        TaskTag::None => None,
        TaskTag::DateTime(iso) => Some(
            text(datetime::format_display(iso))
                .size(12)
                .font(theme::font_medium())
                .color(theme::TEXT_SECONDARY)
                .into(),
        ),
        TaskTag::Urgent => Some(
            container(text("Urgent").size(12).font(theme::font_medium()))
                .padding([3, 10])
                .style(theme::urgent_pill_style)
                .into(),
        ),
        TaskTag::InReview => Some(
            container(text("In review").size(12).font(theme::font_medium()))
                .padding([3, 10])
                .style(theme::review_pill_style)
                .into(),
        ),
    }
}

fn inline_add_form<'a>(draft: &'a NewTaskDraft) -> Element<'a, Message> {
    let title_input = text_input("Add a task...", &draft.title)
        .on_input(Message::DraftTitleChanged)
        .on_submit(Message::SubmitAddTask)
        .padding([8, 10])
        .size(14)
        .style(theme::draft_input_style);

    let tag_row = Row::new()
        .spacing(6)
        .align_y(Vertical::Center)
        .push(tag_chip("None", DraftTagKind::None, draft.tag_kind))
        .push(tag_chip("Urgent", DraftTagKind::Urgent, draft.tag_kind))
        .push(tag_chip("In review", DraftTagKind::InReview, draft.tag_kind))
        .push(tag_chip(
            "Date / Time",
            DraftTagKind::DateTime,
            draft.tag_kind,
        ));

    let add_btn = button(text("Add").size(13).font(theme::font_medium()))
        .padding([6, 14])
        .style(theme::primary_button_style)
        .on_press(Message::SubmitAddTask);

    let cancel_btn = button(text("Cancel").size(13))
        .padding([6, 10])
        .style(theme::icon_button_style)
        .on_press(Message::CancelAddTask);

    let controls_row = row![tag_row, space::horizontal(), cancel_btn, add_btn]
        .spacing(8)
        .align_y(Vertical::Center);

    let mut form_col = Column::new().spacing(10).push(title_input);

    if draft.tag_kind == DraftTagKind::DateTime {
        let dt_input = text_input(
            "e.g. 11:30 AM, 14:30, Thu, Apr 15, or 2026-04-15 14:30",
            &draft.datetime_input,
        )
        .on_input(Message::DraftDateTimeChanged)
        .on_submit(Message::SubmitAddTask)
        .padding([7, 10])
        .size(13)
        .style(theme::draft_input_style);

        form_col = form_col.push(dt_input);
    }

    if let Some(err) = &draft.error {
        form_col = form_col.push(text(err).size(12).color(theme::TAG_URGENT_FG));
    }

    form_col
        .push(controls_row)
        .padding(Padding {
            top: 12.0,
            right: 2.0,
            bottom: 6.0,
            left: 2.0,
        })
        .into()
}

fn tag_chip<'a>(
    label: &'a str,
    kind: DraftTagKind,
    current: DraftTagKind,
) -> Element<'a, Message> {
    let active = kind == current;
    button(text(label).size(11).font(theme::font_medium()))
        .padding([4, 9])
        .style(theme::tag_chip_button_style(active))
        .on_press(Message::DraftTagSelected(kind))
        .into()
}
