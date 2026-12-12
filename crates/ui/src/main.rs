//! Desktop todo app, built with GPUI on top of `todos-core`.

mod app;
mod components;
mod theme;

use anyhow::Context as _;
use gpui::{
  App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, actions, point,
  prelude::*, px, size,
};
use gpui_platform::application;
use todos_core::Db;

use crate::app::TodoApp;
use crate::components::{TITLE_BAR_HEIGHT, TextInput};

actions!(todos, [Quit]);

fn main() -> anyhow::Result<()> {
  // Show gpui's warnings in the terminal (RUST_LOG=info for more).
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

  // Same database as the CLI, so both apps show the same tasks.
  let path = Db::default_path().context("could not prepare the data folder")?;
  let db = Db::open(&path).with_context(|| format!("could not open {}", path.display()))?;

  application().run(move |cx: &mut App| {
    TextInput::bind_keys(cx);
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.on_action(|_: &Quit, cx| cx.quit());

    // macOS apps normally keep running with no windows open; quit instead.
    cx.on_window_closed(|cx, _window_id| {
      if cx.windows().is_empty() {
        cx.quit();
      }
    })
    .detach();

    let bounds = Bounds::centered(None, size(px(760.), px(560.)), cx);
    cx.open_window(
      WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
          // Still used by Mission Control and the Window menu.
          title: Some("Todos".into()),
          // Hide the native title bar; our `TitleBar` draws its own. The
          // red/yellow/green buttons stay, moved to sit inside our bar.
          appears_transparent: true,
          traffic_light_position: Some(point(px(12.), px((TITLE_BAR_HEIGHT - 14.) / 2.))),
        }),
        ..Default::default()
      },
      |window, cx| cx.new(|cx| TodoApp::new(db, window, cx)),
    )
    .detach_and_log_err(cx);

    cx.activate(true);
  });

  Ok(())
}
