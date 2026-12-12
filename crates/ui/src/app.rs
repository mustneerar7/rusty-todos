//! The root view: owns the database and everything on screen.

use gpui::{
  Context, Entity, Focusable, IntoElement, Render, SharedString, Subscription, Window, div,
  prelude::*, px, rgb,
};
use todos_core::{Db, Filter, Task};

use crate::components::{Icon, Submitted, TaskRow, TextInput, TitleBar};
use crate::theme;

/// Sidebar entries, top to bottom.
const FILTERS: [(Filter, &str, Icon); 3] = [
  (Filter::All, "All", Icon::List),
  (Filter::Pending, "Pending", Icon::Circle),
  (Filter::Done, "Done", Icon::CircleCheck),
];

pub struct TodoApp {
  db: Db,
  /// Every task, so the sidebar can count each filter. The list shows only
  /// those matching `filter`.
  tasks: Vec<Task>,
  filter: Filter,
  input: Entity<TextInput>,
  error: Option<SharedString>,
  /// Kept alive for as long as the view; dropping it would stop the events.
  _input_events: Subscription,
}

impl TodoApp {
  pub fn new(db: Db, window: &mut Window, cx: &mut Context<Self>) -> Self {
    let input = cx.new(|cx| TextInput::new("What needs to be done?", cx));
    let input_events = cx.subscribe(&input, |this, _input, Submitted(title), cx| {
      this.change(cx, |db| db.add(title).map(|_| ()));
    });
    window.focus(&input.focus_handle(cx), cx);

    let mut app = TodoApp {
      db,
      tasks: Vec::new(),
      filter: Filter::All,
      input,
      error: None,
      _input_events: input_events,
    };
    app.reload();
    app
  }

  /// Every edit goes through here: write to SQLite, reload, redraw.
  /// SQLite stays the single source of truth, exactly like in the CLI.
  fn change(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&Db) -> todos_core::Result<()>) {
    self.error = edit(&self.db).err().map(|e| e.to_string().into());
    self.reload();
    cx.notify();
  }

  fn reload(&mut self) {
    match self.db.list(Filter::All) {
      Ok(tasks) => self.tasks = tasks,
      Err(e) => self.error = Some(e.to_string().into()),
    }
  }

  /// Switching filters only changes what's shown: no database work needed.
  fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
    self.filter = filter;
    cx.notify();
  }

  fn count(&self, filter: Filter) -> usize {
    self
      .tasks
      .iter()
      .filter(|task| filter.matches(task))
      .count()
  }

  fn label(&self) -> &'static str {
    FILTERS
      .iter()
      .find(|(filter, ..)| *filter == self.filter)
      .map_or("", |(_, label, _)| label)
  }

  /// Left column: filters with counts, and "Clear done" pinned to the bottom.
  fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
    let items = FILTERS.map(|(filter, label, icon)| {
      let active = self.filter == filter;
      let color = rgb(if active { theme::TEXT } else { theme::MUTED });
      div()
        .id(label)
        .group(label)
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_1()
        .cursor_pointer()
        .text_color(color)
        .when(active, |item| item.bg(rgb(theme::SURFACE)))
        .hover(|style| style.text_color(rgb(theme::TEXT)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
        .child(
          // The icon has its own color, so it needs its own hover rule too.
          icon
            .svg()
            .text_color(color)
            .group_hover(label, |style| style.text_color(rgb(theme::TEXT))),
        )
        .child(div().flex_1().child(label))
        .child(self.count(filter).to_string())
    });

    div()
      .w(px(200.))
      .flex_none()
      .flex()
      .flex_col()
      .gap_1()
      .p_4()
      .border_r_1()
      .border_color(rgb(theme::BORDER))
      .children(items)
      .child(div().flex_1()) // pushes "Clear done" to the bottom
      .child(
        div()
          .id("clear-done")
          .group("clear-done")
          .flex()
          .items_center()
          .gap_2()
          .px_3()
          .py_1()
          .text_sm()
          .cursor_pointer()
          .text_color(rgb(theme::MUTED))
          .hover(|style| style.text_color(rgb(theme::TEXT)))
          .on_click(cx.listener(|this, _, _, cx| this.change(cx, |db| db.clear_done().map(|_| ()))))
          .child(
            Icon::Trash
              .svg()
              .text_color(rgb(theme::MUTED))
              .group_hover("clear-done", |style| style.text_color(rgb(theme::TEXT))),
          )
          .child("Clear done"),
      )
  }

  fn render_tasks(&self, cx: &mut Context<Self>) -> impl IntoElement {
    let visible = self.tasks.iter().filter(|task| self.filter.matches(task));
    let rows = visible.map(|task| {
      let (id, done) = (task.id, task.done);
      TaskRow::new(
        task.clone(),
        cx.listener(move |this, _, _, cx| this.change(cx, |db| db.set_done(id, !done))),
        cx.listener(move |this, _, _, cx| this.change(cx, |db| db.delete(id))),
      )
    });

    div()
      .id("tasks")
      .flex()
      .flex_col()
      .flex_1()
      .gap_1()
      .overflow_y_scroll()
      .children(rows)
      .when(self.count(self.filter) == 0, |list| {
        list
          .items_center()
          .justify_center()
          .text_color(rgb(theme::MUTED))
          .child(match self.filter {
            Filter::All => "Nothing to do. Add a task above.",
            Filter::Pending => "All done!",
            Filter::Done => "Nothing completed yet.",
          })
      })
  }
}

impl Render for TodoApp {
  fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let main = div()
      .flex_1()
      .flex()
      .flex_col()
      .gap_4()
      .p_6()
      .child(div().text_2xl().child(self.label()))
      .child(self.input.clone())
      .child(self.render_tasks(cx))
      .when_some(self.error.clone(), |main, error| {
        main.child(div().text_sm().child(error))
      });

    let body = div()
      .flex_1()
      .min_h(px(0.)) // lets the task list scroll instead of growing the window
      .flex()
      .child(self.render_sidebar(cx))
      .child(main);

    div()
      .size_full()
      .flex()
      .flex_col()
      .bg(rgb(theme::BG))
      .text_color(rgb(theme::TEXT))
      .child(TitleBar::new("Rusty Todos"))
      .child(body)
  }
}
