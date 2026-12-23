//! A moeda do app: a mesma nos dois modos e em todos os temas.

use std::sync::LazyLock;

use iced::widget::svg;
use iced::{Element, Length};

const ART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10.5" fill="#f0c25a" stroke="#a8761f" stroke-width="2"/><path d="M12 6.5c.5 3 2.5 5 5.5 5.5-3 .5-5 2.5-5.5 5.5-.5-3-2.5-5-5.5-5.5 3-.5 5-2.5 5.5-5.5z" fill="#fdf0c0"/></svg>"##;

static HANDLE: LazyLock<svg::Handle> = LazyLock::new(|| svg::Handle::from_memory(ART.as_bytes()));

/// Moeda com o lado dado.
#[must_use]
pub fn view_coin<'a, Message: 'a>(side: f32) -> Element<'a, Message> {
    let side = Length::Fixed(side.round());
    svg(HANDLE.clone()).width(side).height(side).into()
}
