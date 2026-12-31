//! As cenas de `estudy-art` na tela: guardadas por tamanho e movidas pela brisa.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use estudy_art::{SCENE_HEIGHT as H, Scene, ThemeMode, covered_corners, scene_svg, staged_scene};
use iced::advanced::svg::Svg;
use iced::widget::canvas::{self, Event, Frame, Geometry};
use iced::widget::svg;
use iced::{Color, Element, Length, Rectangle, Renderer, Theme, mouse};

use crate::motion::{Breeze, Sprite};
use crate::theme::EstudyTheme;

/// Cenas guardadas; redimensionar a janela gera uma por largura.
const KEPT: usize = 24;

/// Cor no formato do SVG, sem a transparência.
pub(crate) fn hex(color: Color) -> String {
    let [r, g, b, _] = color.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

type SceneKey = (Scene, ThemeMode, [u32; 3], [u8; 4]);

static DRAWN: LazyLock<Mutex<HashMap<SceneKey, svg::Handle>>> = LazyLock::new(Mutex::default);

/// Cena pronta para o tamanho dado, reaproveitada entre quadros; `behind` é a cor da superfície
/// em volta, usada nos cantos.
#[must_use]
pub fn scene_handle(
    (scene, mode): (Scene, ThemeMode),
    (width, height): (f32, f32),
    radius: f32,
    behind: Color,
) -> svg::Handle {
    let (width, height) = (width.round(), height.round());
    let key = (
        scene,
        mode,
        [width.to_bits(), height.to_bits(), radius.to_bits()],
        behind.into_rgba8(),
    );
    let mut drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    if drawn.len() >= KEPT && !drawn.contains_key(&key) {
        drawn.clear();
    }
    drawn
        .entry(key)
        .or_insert_with(|| {
            let art = scene_svg((scene, mode), (width, height), radius, &hex(behind));
            svg::Handle::from_memory(art.into_bytes())
        })
        .clone()
}

/// Cena separada em fundo, peças móveis e cantos.
struct Staged {
    backdrop: svg::Handle,
    sprites: Vec<Sprite>,
    corners: svg::Handle,
}

type StageKey = (Scene, ThemeMode, [u32; 3]);

static STAGED: LazyLock<Mutex<HashMap<StageKey, Arc<Staged>>>> = LazyLock::new(Mutex::default);

/// A cena pronta para mexer no tamanho dado, reaproveitada entre quadros.
fn staged(look: (Scene, ThemeMode), (width, height): (f32, f32), radius: f32) -> Arc<Staged> {
    let (width, height) = (width.round(), height.round());
    let key = (
        look.0,
        look.1,
        [width.to_bits(), height.to_bits(), radius.to_bits()],
    );
    let mut kept = STAGED.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.len() >= KEPT && !kept.contains_key(&key) {
        kept.clear();
    }
    let stage = kept.entry(key).or_insert_with(|| {
        let stage = staged_scene(look, (width, height));
        let corners = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {H}\">{}</svg>",
            stage.width,
            covered_corners((stage.width, H), radius * H / height.max(1.0), "#000000")
        );
        Arc::new(Staged {
            backdrop: svg::Handle::from_memory(stage.backdrop.into_bytes()),
            sprites: stage.actors.into_iter().map(Sprite::new).collect(),
            corners: svg::Handle::from_memory(corners.into_bytes()),
        })
    });
    Arc::clone(stage)
}

struct Banner {
    stage: Arc<Staged>,
    behind: Color,
    breeze: bool,
}

impl<Message> canvas::Program<Message> for Banner {
    type State = Breeze;

    fn update(
        &self,
        breeze: &mut Breeze,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        self.breeze
            .then(|| breeze.update(event, bounds, cursor))
            .flatten()
    }

    fn draw(
        &self,
        breeze: &Breeze,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let area = Rectangle::with_size(bounds.size());
        frame.draw_svg(area, &self.stage.backdrop);
        for sprite in &self.stage.sprites {
            sprite.draw(&mut frame, breeze.time(), bounds.height / H);
        }
        let corners = Svg::new(self.stage.corners.clone()).color(self.behind);
        frame.draw_svg(area, corners);
        vec![frame.into_geometry()]
    }
}

/// A cena como faixa de cantos arredondados; com `breeze`, ela se mexe ao abrir e com o ponteiro
/// em cima.
#[must_use]
pub fn view_scene<'a, Message: 'a>(
    scene: Scene,
    breeze: bool,
    theme: EstudyTheme,
    (width, height): (f32, f32),
) -> Element<'a, Message> {
    canvas::Canvas::new(Banner {
        stage: staged((scene, theme.mode), (width, height), theme.card_radius()),
        behind: theme.bg,
        breeze,
    })
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .into()
}
