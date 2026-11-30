use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    Column, Row, button, checkbox, column, container, responsive, row, rule, scrollable, space, text,
    text_input,
};
use iced::{Element, Length, Padding};

use crate::model::{DraftTagKind, Filter, MemberId, NewTaskDraft, TaskItem, TaskTag};
use crate::theme;

#[derive(Debug, Clone)]
pub enum Message {
    ToggleTask(u64),
    DeleteTask(u64),
    SetFilter(Filter),
    OpenAddTask(MemberId),
    CancelAddTask,
    DraftTitleChanged(String),
    DraftTagSelected(DraftTagKind),
    DraftTimeChanged(String),
    SubmitAddTask,
}

pub fn view<'a>(
    tasks: &'a [TaskItem],
    filter: Filter,
    draft: Option<&'a NewTaskDraft>,
) -> Element<'a, Message> {
    let open_count = tasks.iter().filter(|t| !t.done).count();
    let done_count = tasks.iter().filter(|t| t.done).count();

    let body = responsive(move |size| {
        let header = build_header(open_count, done_count, filter);
        let two_columns = size.width >= 760.0;

        let grid: Element<'_, Message> = if two_columns {
            let top_row = Row::new()
                .spacing(18)
                .push(container(member_card(MemberId::Alex, tasks, filter, draft)).width(Length::Fill))
                .push(container(member_card(MemberId::Elena, tasks, filter, draft)).width(Length::Fill));

            let bottom_row = Row::new()
                .spacing(18)
                .push(container(member_card(MemberId::Marcus, tasks, filter, draft)).width(Length::Fill))
                .push(container(member_card(MemberId::Sarah, tasks, filter, draft)).width(Length::Fill));

            column![top_row, bottom_row].spacing(18).into()
        } else {
            let mut stack = Column::new().spacing(14);
            for member in MemberId::ALL {
                stack = stack.push(member_card(member, tasks, filter, draft));
            }
            stack.into()
        };

        let content = column![header, grid]
            .spacing(22)
            .max_width(1040)
            .width(Length::Fill);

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

fn build_header<'a>(open_count: usize, done_count: usize, filter: Filter) -> Element<'a, Message> {
    let title = text("Team tasks")
        .size(28)
        .font(theme::font_bold())
        .color(theme::TEXT_PRIMARY);

    let subtitle = text(format!(
        "Mon, Nov 30 · {open_count} open · {done_count} done"
    ))
    .size(14)
    .color(theme::TEXT_SECONDARY);

    let title_block = column![title, subtitle].spacing(4);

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

    row![title_block, space::horizontal(), filter_bar]
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 0.0,
            right: 4.0,
            bottom: 0.0,
            left: 4.0,
        })
        .into()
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
    member: MemberId,
    tasks: &'a [TaskItem],
    filter: Filter,
    draft: Option<&'a NewTaskDraft>,
) -> Element<'a, Message> {
    let member_open = tasks
        .iter()
        .filter(|t| t.member == member && !t.done)
        .count();

    let visible_tasks: Vec<&TaskItem> = tasks
        .iter()
        .filter(|t| t.member == member)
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
    .style(theme::avatar_style(member));

    let name = text(member.name())
        .size(16)
        .font(theme::font_semibold())
        .color(theme::TEXT_PRIMARY);

    let count_label = text(format!("{member_open} open"))
        .size(13)
        .color(theme::TEXT_SECONDARY);

    let is_adding_here = draft.is_some_and(|d| d.member == member);

    let add_btn = button(
        text(if is_adding_here { "×" } else { "+" })
            .size(16)
            .font(theme::font_medium()),
    )
    .padding([3, 9])
    .style(theme::icon_button_style)
    .on_press(if is_adding_here {
        Message::CancelAddTask
    } else {
        Message::OpenAddTask(member)
    });

    let card_header = row![avatar, name, space::horizontal(), count_label, add_btn]
        .spacing(12)
        .align_y(Vertical::Center)
        .padding(Padding {
            top: 2.0,
            right: 0.0,
            bottom: 12.0,
            left: 0.0,
        });

    let mut card_col = Column::new().push(card_header);

    if visible_tasks.is_empty() && !is_adding_here {
        card_col = card_col
            .push(rule::horizontal(1).style(theme::divider_style))
            .push(
                container(
                    text("No tasks in this view")
                        .size(13)
                        .color(theme::TEXT_FAINT),
                )
                .padding([14, 4]),
            );
    } else {
        for task in visible_tasks {
            card_col = card_col
                .push(rule::horizontal(1).style(theme::divider_style))
                .push(task_row(task));
        }
    }

    if let Some(d) = draft.filter(|d| d.member == member) {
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
        TaskTag::Time(label) => Some(
            text(label)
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

    let mut tag_row = Row::new()
        .spacing(6)
        .align_y(Vertical::Center)
        .push(tag_chip("None", DraftTagKind::None, draft.tag_kind))
        .push(tag_chip("Urgent", DraftTagKind::Urgent, draft.tag_kind))
        .push(tag_chip("In review", DraftTagKind::InReview, draft.tag_kind))
        .push(tag_chip("Time", DraftTagKind::Time, draft.tag_kind));

    if draft.tag_kind == DraftTagKind::Time {
        tag_row = tag_row.push(
            text_input("e.g. 3:00 PM", &draft.time_text)
                .on_input(Message::DraftTimeChanged)
                .on_submit(Message::SubmitAddTask)
                .padding([5, 8])
                .size(12)
                .width(105)
                .style(theme::draft_input_style),
        );
    }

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

    column![title_input, controls_row]
        .spacing(10)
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
