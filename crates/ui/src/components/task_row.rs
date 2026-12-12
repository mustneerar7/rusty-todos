use gpui::{App, ClickEvent, IntoElement, RenderOnce, Window, div, prelude::*, px, rgb};
use todos_core::Task;

use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TaskRow {
  task: Task,
  on_toggle: ClickHandler,
  on_delete: ClickHandler,
}

impl TaskRow {
  pub fn new(
    task: Task,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_delete: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
  ) -> Self {
    TaskRow {
      task,
      on_toggle: Box::new(on_toggle),
      on_delete: Box::new(on_delete),
    }
  }
}

impl RenderOnce for TaskRow {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let id = self.task.id as u64;
    let done = self.task.done;

    let checkbox = div()
      .size(px(18.))
      .flex()
      .flex_none()
      .items_center()
      .justify_center()
      .border_1()
      .text_xs()
      .border_color(rgb(if done { theme::TEXT } else { theme::MUTED }))
      .when(done, |checkbox| {
        checkbox
          .bg(rgb(theme::TEXT))
          .text_color(rgb(theme::BG))
          .child("✓")
      });

    let title = div()
      .flex_1()
      .text_color(rgb(if done { theme::MUTED } else { theme::TEXT }))
      .when(done, |title| title.line_through())
      .child(self.task.title);

    div()
      .id(("task", id))
      .group("task")
      .flex()
      .items_center()
      .gap_2()
      .px_2()
      .py_2()
      .hover(|style| style.bg(rgb(theme::SURFACE)))
      .child(
        // Checkbox and title together form one big click target.
        div()
          .id(("toggle", id))
          .flex()
          .flex_1()
          .items_center()
          .gap_3()
          .cursor_pointer()
          .on_click(self.on_toggle)
          .child(checkbox)
          .child(title),
      )
      .child(
        // Hidden until the row is hovered.
        div()
          .id(("delete", id))
          .px_2()
          .cursor_pointer()
          .text_color(gpui::transparent_black())
          .group_hover("task", |style| style.text_color(rgb(theme::MUTED)))
          .hover(|style| style.text_color(rgb(theme::TEXT)))
          .on_click(self.on_delete)
          .child("✕"),
      )
  }
}
