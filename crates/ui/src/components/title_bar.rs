use gpui::{
  App, IntoElement, MouseButton, RenderOnce, SharedString, Window, div, prelude::*, px, rgb,
};

use crate::theme;

pub const TITLE_BAR_HEIGHT: f32 = 32.;

#[derive(IntoElement)]
pub struct TitleBar {
  title: SharedString,
}

impl TitleBar {
  pub fn new(title: impl Into<SharedString>) -> Self {
    TitleBar {
      title: title.into(),
    }
  }
}

impl RenderOnce for TitleBar {
  fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
      .h(px(TITLE_BAR_HEIGHT))
      .w_full()
      .flex_none()
      .flex()
      .items_center()
      .justify_center()
      .border_b_1()
      .border_color(rgb(theme::BORDER))
      .text_sm()
      .text_color(rgb(theme::MUTED))
      // With the native title bar gone, this is what moves the window.
      // Double-click does whatever the user chose in System Settings
      // (zoom or minimize), like a native title bar.
      .on_mouse_down(MouseButton::Left, |event, window, _cx| {
        if event.click_count == 2 {
          window.titlebar_double_click();
        } else {
          window.start_window_move();
        }
      })
      .child(self.title)
  }
}
