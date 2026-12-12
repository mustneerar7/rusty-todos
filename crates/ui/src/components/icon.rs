use gpui::{Svg, prelude::*, svg};

#[derive(Debug, Clone, Copy)]
pub enum Icon {
  List,
  Circle,
  CircleCheck,
  Trash,
}

impl Icon {
  fn bytes(self) -> &'static [u8] {
    match self {
      Icon::List => include_bytes!("../../assets/icons/list.svg"),
      Icon::Circle => include_bytes!("../../assets/icons/circle.svg"),
      Icon::CircleCheck => include_bytes!("../../assets/icons/circle-check.svg"),
      Icon::Trash => include_bytes!("../../assets/icons/trash.svg"),
    }
  }

  pub fn svg(self) -> Svg {
    svg().data(self.bytes()).size_4().flex_none()
  }
}
