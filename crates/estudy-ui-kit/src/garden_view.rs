//! O Jardim na tela: onde cada planta fica, o toque nela e o passeio do pet.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use estudy_domain::{Ornament, Species, Stage};
use iced::time::Instant;
use iced::widget::canvas::{self, Canvas, Event, Frame, Geometry, Path, Stroke, Text};
use iced::widget::{Stack, svg};
use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, alignment, mouse, window,
};

use crate::flora::{FloraMood, view_flora};
use crate::fonts::{FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM};
use crate::motion::{Breeze, Sprite, redraw};
use crate::pet::pet_handle;
use crate::pet_motion::PetClock;
use crate::scene::hex;
use crate::theme::{CategoryColor, EstudyTheme, RADIUS_CARD, RADIUS_CHIP, RADIUS_PILL};
use estudy_art::{
    GardenLight, Iso, PLANT_FRAME, Plot, Soil, airborne, bed, horizon, lone_ornament, lone_plant,
    next_spot, nursery_center, ornament_scene, patio, portrait, scenery, tag,
};
use estudy_art::{Moment, Pen, PetLook, PetPose, ThemeMode, at};

/// Desenhos guardados; redimensionar a janela gera um por tamanho.
const KEPT: usize = 160;
/// O pet leva isto para chegar à planta tocada.
const WALK: Duration = Duration::from_millis(1600);
/// Abaixo desta largura os rótulos do dia mostram só a hora.
const NARROW: f32 = 1200.0;

static DRAWN: LazyLock<Mutex<HashMap<u64, svg::Handle>>> = LazyLock::new(Mutex::default);

/// Desenho guardado pela chave; monta só na primeira vez.
pub(crate) fn drawn(key: impl Hash, art: impl FnOnce() -> String) -> svg::Handle {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    let mut kept = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    let key = hasher.finish();
    if kept.len() >= KEPT && !kept.contains_key(&key) {
        kept.clear();
    }
    kept.entry(key)
        .or_insert_with(|| svg::Handle::from_memory(art().into_bytes()))
        .clone()
}

/// Período mostrado de uma vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GardenSpan {
    /// Doze canteiros, um por bloco.
    Day,
    /// Sete faixas, uma por dia.
    Week,
    /// Calendário.
    Month,
    /// Doze canteiros, um por mês.
    Year,
}

/// Planta de um canteiro.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BedPlant {
    /// Número devolvido ao tocar nela.
    pub id: usize,
    /// Espécie.
    pub species: Species,
    /// Tamanho.
    pub stage: Stage,
    /// Cor da plaquinha.
    pub tag: Option<CategoryColor>,
    /// Título, assunto e horário, mostrados com o ponteiro em cima.
    pub hint: [String; 3],
}

/// Canteiro do período.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GardenBed {
    /// Plantas, na ordem em que entraram.
    pub plants: Vec<BedPlant>,
    /// Rótulo inteiro e o curto, para janela estreita.
    pub label: Option<[String; 2]>,
    /// Hoje, ou o mês de hoje.
    pub today: bool,
    /// Espera o próximo bloco.
    pub next: bool,
    /// Terra.
    pub soil: Soil,
}

impl Default for GardenBed {
    fn default() -> Self {
        Self {
            plants: Vec::new(),
            label: None,
            today: false,
            next: false,
            soil: Soil::Tilled,
        }
    }
}

/// Tudo o que a cena mostra.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GardenView {
    /// Período.
    pub span: GardenSpan,
    /// Canteiros: 12 no dia e no ano, 7 na semana e semanas inteiras no mês.
    pub beds: Vec<GardenBed>,
    /// Mudas esperando no viveiro.
    pub nursery: Vec<Species>,
    /// Planta destacada.
    pub selected: Option<usize>,
    /// O pet vai até a planta destacada.
    pub follow: bool,
    /// Luz da hora.
    pub light: GardenLight,
    /// Enfeite ganho em Conquistas.
    pub ornament: Option<Ornament>,
}

/// Onde a pessoa tocou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GardenTouch {
    /// Uma planta.
    Plant(usize),
    /// O canteiro do próximo bloco.
    Next,
    /// O viveiro.
    Nursery,
}

#[derive(Debug, Clone)]
struct Spot {
    center: (f32, f32),
    scale: f32,
    plant: BedPlant,
}

struct Placed {
    plot: Plot,
    spots: Vec<Spot>,
    next: Option<(f32, f32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ink {
    Pill,
    Strong,
    Wood,
    Soil,
}

struct Label {
    center: (f32, f32),
    text: String,
    ink: Ink,
}

/// Posições de tudo na cena, para uma largura e altura.
struct Map {
    beds: Vec<Placed>,
    labels: Vec<Label>,
    /// Metade da largura de um canteiro de um por um.
    half: f32,
    iso: Iso,
    /// Escala dos enfeites.
    props: f32,
    pet: (f32, f32),
    nursery: Rectangle,
}

/// Colunas, linhas, vão entre colunas, vão entre linhas, folga acima e altura da madeira.
fn grid(view: &GardenView) -> (f32, f32, (f32, f32), f32, f32) {
    match view.span {
        GardenSpan::Day => (4.0, 3.0, (0.24, 0.24), 0.6, 16.0),
        GardenSpan::Week => (7.0, 4.0, (0.14, 0.0), 0.6, 13.0),
        GardenSpan::Month => (
            7.0,
            at(view.beds.len().div_ceil(7)),
            (0.09, 0.09),
            0.55,
            10.0,
        ),
        GardenSpan::Year => (4.0, 3.0, (0.2, 0.2), 0.34, 14.0),
    }
}

const QUARTERS: [(f32, f32); 4] = [(0.3, 0.3), (0.72, 0.3), (0.3, 0.72), (0.72, 0.72)];

impl Map {
    fn new(view: &GardenView, (w, h): (f32, f32)) -> Self {
        let (cols, rows, gaps, tall, depth) = grid(view);
        let across = (cols - 1.0).mul_add(gaps.0, cols);
        let deep = (rows - 1.0).mul_add(gaps.1, rows);
        let top = horizon(h) - 22.0;
        let bottom = h - if view.span == GardenSpan::Day {
            26.0
        } else {
            34.0
        };
        let reach = across + deep;
        let half = (w * 0.8 / reach).min((bottom - top - depth) / reach.mul_add(0.5, tall));
        let slack = (bottom - top - depth - tall * half) - reach * half / 2.0;
        let iso = Iso {
            origin: (
                (across - deep).mul_add(-half / 2.0, w / 2.0),
                top + tall * half + slack / 2.0,
            ),
            half,
            depth,
        };
        let props = (w / 1400.0).clamp(0.6, 1.25);
        let right = iso.place((across, 0.0)).0;
        let nursery = nursery_center((w, h), props);
        let size = Size::new(150.0 * props, 128.0 * props);
        let mut map = Self {
            beds: Vec::with_capacity(view.beds.len()),
            labels: Vec::new(),
            half,
            iso,
            props,
            pet: (
                (w - 90.0 * props).min(right + half * 0.2),
                h * 0.47 - 16.0 * props,
            ),
            nursery: Rectangle::new(
                Point::new(nursery.0 - size.width / 2.0, nursery.1 - 96.0 * props),
                size,
            ),
        };
        for (index, garden_bed) in view.beds.iter().enumerate() {
            let slot = match view.span {
                GardenSpan::Week => (index, 0),
                GardenSpan::Month => (index % 7, index / 7),
                GardenSpan::Day | GardenSpan::Year => (index % 4, index / 4),
            };
            let corner = (at(slot.0) * (1.0 + gaps.0), at(slot.1) * (1.0 + gaps.1));
            map.place(view, garden_bed, corner, w);
        }
        if view.span == GardenSpan::Month {
            for (col, day) in ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"]
                .into_iter()
                .enumerate()
            {
                let (x, y) = iso.place((at(col).mul_add(1.0 + gaps.0, 0.5), deep));
                map.label((x - 14.0, y + depth + 12.0), day, Ink::Pill);
            }
        }
        if !view.nursery.is_empty() {
            let text = format!("viveiro · {}", view.nursery.len());
            let spot = (nursery.0, nursery.1 + 17.0 * props * 0.95);
            map.label(spot, &text, Ink::Wood);
        }
        let sign = (w * 0.87 - 1.0, h * 0.77 - 39.0 * props);
        map.label(sign, "seu jardim", Ink::Wood);
        // De trás para a frente, para a madeira da frente cobrir a de trás.
        map.beds.sort_by(|a, b| {
            let near = |bed: &Placed| bed.plot.corner.0 + bed.plot.corner.1;
            near(a).total_cmp(&near(b))
        });
        map
    }

    fn label(&mut self, center: (f32, f32), text: &str, ink: Ink) {
        self.labels.push(Label {
            center,
            text: text.to_string(),
            ink,
        });
    }

    fn place(&mut self, view: &GardenView, source: &GardenBed, corner: (f32, f32), width: f32) {
        let span = view.span;
        let (x, y) = corner;
        let (iso, half) = (self.iso, self.half);
        let count = source.plants.len();
        // Lugar de cada planta no canteiro, distância do centro até o chão e escala.
        let (cells, drop, scale): (Vec<(f32, f32)>, f32, f32) = match span {
            GardenSpan::Day => (
                vec![(0.5, 0.5); count],
                4.0,
                half / if half > 110.0 { 86.0 } else { 74.0 },
            ),
            GardenSpan::Week if count > 4 => (
                (0..count)
                    .map(|i| {
                        let side = if i % 2 == 1 { 0.73 } else { 0.29 };
                        (side, at(i).mul_add(0.47, 0.34))
                    })
                    .collect(),
                3.0,
                half / 76.0,
            ),
            GardenSpan::Week => (
                (0..count).map(|i| (0.5, 0.5 + at(i))).collect(),
                3.0,
                half / 58.0,
            ),
            GardenSpan::Month if count == 1 => (vec![(0.52, 0.52)], 2.0, half / 78.0),
            GardenSpan::Month => (
                QUARTERS.into_iter().take(count).collect(),
                2.0,
                half / 118.0,
            ),
            GardenSpan::Year => (scattered(count), 1.0, half / 215.0),
        };
        let mut spots: Vec<Spot> = source
            .plants
            .iter()
            .zip(cells)
            .map(|(plant, (u, v))| {
                let (cx, cy) = iso.place((x + u, y + v));
                Spot {
                    center: (cx, cy + drop),
                    scale,
                    plant: plant.clone(),
                }
            })
            .collect();
        spots.sort_by(|a, b| a.center.1.total_cmp(&b.center.1));

        if let Some([long, short]) = &source.label {
            let front = if span == GardenSpan::Week { 4.0 } else { 1.0 };
            let (lx, ly) = iso.place((x + 0.5, y + front));
            let (spot, ink) = match span {
                GardenSpan::Day => ((lx + half * 0.16, ly + iso.depth - 2.0), Ink::Pill),
                GardenSpan::Week => ((lx - 10.0, ly + iso.depth + 17.0), Ink::Pill),
                GardenSpan::Month => ((lx, ly - 9.0), Ink::Soil),
                GardenSpan::Year => ((lx, ly + iso.depth + 2.0), Ink::Pill),
            };
            let strong = match span {
                GardenSpan::Day => {
                    let first = source.plants.first().map(|plant| plant.id);
                    first.is_some() && first == view.selected
                }
                _ => source.today,
            };
            let ink = if ink == Ink::Pill && strong {
                Ink::Strong
            } else {
                ink
            };
            let text = if width < NARROW { short } else { long };
            self.label(spot, text, ink);
        }
        let center = iso.place((x + 0.5, y + 0.5));
        self.beds.push(Placed {
            plot: Plot {
                corner,
                size: (1.0, if span == GardenSpan::Week { 4.0 } else { 1.0 }),
                soil: source.soil,
                marked: source.today && span == GardenSpan::Month,
            },
            spots,
            next: source.next.then_some((center.0, center.1 + 4.0)),
        });
    }

    fn spots(&self) -> impl DoubleEndedIterator<Item = &Spot> {
        self.beds.iter().flat_map(|bed| &bed.spots)
    }

    /// O que está sob o ponteiro, da frente para trás.
    fn touch(&self, view: &GardenView, point: Point) -> Option<GardenTouch> {
        let inside = |(cx, cy): (f32, f32), scale: f32, height: f32| {
            let (dx, dy) = ((point.x - cx) / scale, (point.y - cy) / scale);
            dx.abs() <= 32.0 && (-height..=14.0).contains(&dy)
        };
        if let Some(spot) = self
            .spots()
            .rev()
            .find(|spot| inside(spot.center, spot.scale, reach(spot.plant.stage)))
        {
            return Some(GardenTouch::Plant(spot.plant.id));
        }
        let next = self.beds.iter().filter_map(|bed| bed.next);
        if next
            .into_iter()
            .any(|center| inside(center, self.half / 80.0, 34.0))
        {
            return Some(GardenTouch::Next);
        }
        (!view.nursery.is_empty() && self.nursery.contains(point)).then_some(GardenTouch::Nursery)
    }
}

/// Altura que responde ao toque.
const fn reach(stage: Stage) -> f32 {
    match stage {
        Stage::Sprout => 24.0,
        Stage::Young => 56.0,
        Stage::Formed => 82.0,
        Stage::Full => 104.0,
    }
}

/// Até dezesseis lugares espalhados num canteiro.
fn scattered(count: usize) -> Vec<(f32, f32)> {
    let mut cells: Vec<(f32, f32)> = (0..16)
        .map(|i| (at(i % 4).mul_add(0.22, 0.17), at(i / 4).mul_add(0.22, 0.17)))
        .collect();
    cells.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
    let count = count.min(16);
    (0..count).map(|i| cells[i * 16 / count]).collect()
}

fn beds_art(map: &Map, night: bool, theme: EstudyTheme) -> String {
    // A plaquinha tem a cor viva do claro; a luz da hora escurece depois.
    let mut day = theme;
    day.mode = ThemeMode::Light;
    let mut pen = Pen::default();
    for placed in &map.beds {
        bed(&mut pen, map.iso, &placed.plot);
        if let Some(center) = placed.next {
            next_spot(&mut pen, center, map.half / 80.0);
        }
        for spot in &placed.spots {
            pen.group(spot.center, spot.scale, |pen| {
                pen.mound(21.0);
                pen.plant_at(spot.plant.species, spot.plant.stage, night);
                if let Some(color) = spot.plant.tag {
                    tag(pen, &hex(color.solid(day)));
                }
            });
        }
    }
    pen.0
}

struct Garden {
    view: GardenView,
    theme: EstudyTheme,
    companion: Option<PetLook>,
    animated: bool,
}

impl Garden {
    fn map(&self, size: Size) -> Map {
        Map::new(&self.view, (size.width.round(), size.height.round()))
    }
}

/// Fundo: tudo o que não muda com o toque.
struct Backdrop(Rc<Garden>);

impl<Message> canvas::Program<Message> for Backdrop {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let garden = &self.0;
        let (w, h) = (bounds.width.round(), bounds.height.round());
        let looks: Vec<_> = garden
            .view
            .beds
            .iter()
            .map(|bed| {
                let plants: Vec<_> = bed
                    .plants
                    .iter()
                    .map(|plant| (plant.species, plant.stage, plant.tag))
                    .collect();
                (plants, bed.today, bed.next, bed.soil)
            })
            .collect();
        let key = (
            (
                garden.view.span,
                looks,
                &garden.view.nursery,
                garden.view.ornament,
            ),
            garden.view.light,
            [w.to_bits(), h.to_bits()],
            garden.theme.bg.into_rgba8(),
        );
        let art = drawn(key, || {
            let map = garden.map(bounds.size());
            scenery(
                garden.view.light,
                (w, h),
                map.props,
                (&garden.view.nursery, garden.view.ornament),
                &beds_art(&map, garden.view.light.is_night(), garden.theme),
                (RADIUS_CARD, &hex(garden.theme.bg)),
            )
        });
        let mut frame = Frame::new(renderer, bounds.size());
        frame.draw_svg(Rectangle::with_size(bounds.size()), &art);
        vec![frame.into_geometry()]
    }
}

/// Passeio do pet: de onde saiu, para onde vai e quando começou.
#[derive(Default)]
struct Stroll {
    from: Option<(f32, f32)>,
    to: (f32, f32),
    size: Size,
    since: Option<Instant>,
    share: f32,
    clock: PetClock,
    breeze: Breeze,
}

impl Stroll {
    fn spot(&self) -> (f32, f32) {
        let from = self.from.unwrap_or(self.to);
        let k = self.share;
        (
            (self.to.0 - from.0).mul_add(k, from.0),
            (self.to.1 - from.1).mul_add(k, from.1),
        )
    }

    const fn walking(&self) -> bool {
        self.since.is_some()
    }

    /// Se o destino fica à esquerda.
    fn leftwards(&self) -> bool {
        self.from.is_some_and(|from| self.to.0 < from.0)
    }

    const fn pose(&self) -> PetPose {
        if self.walking() {
            PetPose::Walk
        } else {
            PetPose::Sit
        }
    }
}

/// Lugar do pet com as patas em `spot`.
fn pet_area(pose: PetPose, (x, y): (f32, f32), props: f32) -> Rectangle {
    // O quadro de andar é mais largo; a escala do desenho fica igual à de sentado.
    let width = if pose == PetPose::Walk { 75.0 } else { 62.0 } * props;
    let height = pose.height(width);
    Rectangle::new(
        Point::new(x - width / 2.0, y - height),
        Size::new(width, height),
    )
}

/// Planta destacada e o pet, por cima do fundo.
struct Front(Rc<Garden>);

impl Front {
    fn goal(&self, map: &Map) -> (f32, f32) {
        let chosen = self.0.view.selected.filter(|_| self.0.view.follow);
        let spot = map
            .spots()
            .find(|spot| Some(spot.plant.id) == chosen)
            .map(|spot| spot.center);
        spot.map_or(map.pet, |(x, y)| {
            (x - 54.0 * map.props, y + 12.0 * map.props)
        })
    }
}

impl<Message> canvas::Program<Message> for Front {
    type State = Stroll;

    fn update(
        &self,
        stroll: &mut Stroll,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let map = self.0.map(bounds.size());
        let goal = self.goal(&map);
        let pose = stroll.pose();
        let area = pet_area(pose, stroll.spot(), map.props) + (bounds.position() - Point::ORIGIN);
        let next = if self.0.animated {
            let pet = self.0.companion.and_then(|look| {
                stroll
                    .clock
                    .update(event, (look.rarity(), pose, area), cursor)
            });
            let air = stroll.breeze.request(event, bounds, cursor);
            pet.into_iter().chain(air).min().map(redraw)
        } else {
            None
        };
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return next;
        };
        if stroll.from.is_none() || stroll.size != bounds.size() || !self.0.animated {
            *stroll = Stroll {
                from: Some(goal),
                to: goal,
                size: bounds.size(),
                clock: std::mem::take(&mut stroll.clock),
                breeze: std::mem::take(&mut stroll.breeze),
                ..Stroll::default()
            };
            return next;
        }
        if stroll.to != goal {
            stroll.from = Some(stroll.spot());
            stroll.to = goal;
            stroll.since = Some(*now);
            stroll.share = 0.0;
        }
        let Some(since) = stroll.since else {
            return next;
        };
        stroll.share = (now.duration_since(since).as_secs_f32() / WALK.as_secs_f32()).min(1.0);
        if stroll.share >= 1.0 {
            stroll.since = None;
        }
        Some(canvas::Action::request_redraw())
    }

    fn draw(
        &self,
        stroll: &Stroll,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let garden = &self.0;
        let map = garden.map(bounds.size());
        let mut frame = Frame::new(renderer, bounds.size());
        let size = (bounds.width, bounds.height);
        for actor in airborne(garden.view.light, size, map.props) {
            Sprite::new(actor).draw(&mut frame, stroll.breeze.time(), 1.0);
        }
        if let Some(spot) = map
            .spots()
            .find(|spot| Some(spot.plant.id) == garden.view.selected)
        {
            draw_chosen(&mut frame, spot, garden.view.light);
        }
        if let Some(look) = garden.companion {
            let spot = if stroll.from.is_some() {
                stroll.spot()
            } else {
                self.goal(&map)
            };
            let pose = stroll.pose();
            let mut area = pet_area(pose, spot, map.props);
            let (moment, lift) = if garden.animated {
                stroll.clock.now(look.rarity(), pose)
            } else {
                (Moment::default(), 0.0)
            };
            area.y -= lift * area.width;
            let moment = Moment {
                flip: stroll.walking() && stroll.leftwards(),
                ..moment
            };
            frame.draw_svg(area, &pet_handle(look, pose, moment));
        }
        vec![frame.into_geometry()]
    }
}

fn draw_chosen(frame: &mut Frame, spot: &Spot, light: GardenLight) {
    let (x, y) = spot.center;
    let ring = Path::new(|path| {
        path.ellipse(canvas::path::arc::Elliptical {
            center: Point::new(x, y + 3.0 * spot.scale),
            radii: iced::Vector::new(38.0 * spot.scale, 15.0 * spot.scale),
            rotation: iced::Radians(0.0),
            start_angle: iced::Radians(0.0),
            end_angle: iced::Radians(std::f32::consts::TAU),
        });
    });
    frame.fill(&ring, Color::from_rgb8(0xf3, 0xe3, 0xb4));
    frame.stroke(
        &ring,
        Stroke::default()
            .with_color(Color::WHITE)
            .with_width(2.6 * spot.scale.max(0.6)),
    );
    let look = (spot.plant.species, spot.plant.stage);
    let [fx, fy, fw, fh] = match spot.plant.stage {
        Stage::Sprout => [-23.0, -51.0, 46.0, 61.0],
        _ => PLANT_FRAME,
    };
    let area = Rectangle::new(
        Point::new(x + fx * spot.scale, y + fy * spot.scale),
        Size::new(fw * spot.scale, fh * spot.scale),
    );
    frame.draw_svg(area, &plant_handle(light, look, None));
}

/// Rótulos, dica do ponteiro e toques.
struct Notes<Message> {
    garden: Rc<Garden>,
    on_touch: fn(GardenTouch) -> Message,
}

fn note(frame: &mut Frame, text: String, position: Point, (color, size): (Color, f32)) {
    frame.fill_text(Text {
        content: text,
        position,
        color,
        size: size.into(),
        font: FONT_SANS_SEMIBOLD,
        align_x: alignment::Horizontal::Center.into(),
        align_y: alignment::Vertical::Center,
        ..Text::default()
    });
}

/// Largura aproximada de um texto curto na fonte da interface.
fn text_width(text: &str, size: f32) -> f32 {
    at(text.chars().count()) * size * 0.56
}

impl<Message> Notes<Message> {
    fn draw_label(&self, frame: &mut Frame, label: &Label) {
        let theme = self.garden.theme;
        let size = theme.fs(12.0);
        let (x, y) = label.center;
        let center = Point::new(x, y);
        let ink = match label.ink {
            Ink::Pill => theme.text_primary,
            Ink::Strong => theme.on_accent,
            Ink::Wood => Color::from_rgb8(0x4a, 0x3a, 0x26),
            Ink::Soil => Color::from_rgb8(0xf9, 0xf0, 0xda),
        };
        if matches!(label.ink, Ink::Pill | Ink::Strong) {
            let area = Size::new(text_width(&label.text, size) + 20.0, size + 9.0);
            let corner = Point::new(x - area.width / 2.0, y - area.height / 2.0);
            let fill = if label.ink == Ink::Strong {
                theme.accent
            } else {
                theme.card
            };
            frame.fill(
                &Path::rounded_rectangle(corner, area, (area.height / 2.0).min(RADIUS_PILL).into()),
                fill,
            );
        }
        let size = match label.ink {
            Ink::Wood => 12.0 * self.garden.map_scale(frame.size()),
            _ => size,
        };
        note(frame, label.text.clone(), center, (ink, size));
    }

    fn draw_hint(&self, frame: &mut Frame, spot: &Spot) {
        let theme = self.garden.theme;
        let [title, subject, when] = &spot.plant.hint;
        let widest = [subject, when]
            .into_iter()
            .map(|line| text_width(line, theme.fs(12.5)))
            .fold(text_width(title, theme.fs(16.0)), f32::max);
        let area = Size::new(widest.clamp(120.0, 300.0) + 28.0, theme.fs(64.0) + 14.0);
        let (x, y) = spot.center;
        let left = if x + 30.0 + area.width > frame.width() {
            x - 30.0 - area.width
        } else {
            x + 30.0
        };
        let top = (y - 90.0 * spot.scale)
            .min(frame.height() - area.height - 8.0)
            .max(8.0);
        let corner = Point::new(left, top);
        let shape = Path::rounded_rectangle(corner, area, RADIUS_CHIP.into());
        frame.fill(&shape, theme.card);
        frame.stroke(
            &shape,
            Stroke::default()
                .with_color(theme.border_subtle)
                .with_width(1.0),
        );
        let mut line = |text: &String, y: f32, size: f32, font, color| {
            frame.fill_text(Text {
                content: text.clone(),
                position: Point::new(corner.x + 14.0, corner.y + 8.0 + theme.fs(y)),
                color,
                size: theme.fs(size).into(),
                font,
                ..Text::default()
            });
        };
        line(title, 0.0, 16.0, FONT_SERIF_MEDIUM, theme.text_primary);
        line(subject, 24.0, 12.5, FONT_SANS_MEDIUM, theme.text_primary);
        line(when, 43.0, 12.5, FONT_SANS_MEDIUM, theme.text_muted);
    }
}

impl Garden {
    /// Escala dos enfeites nesta largura, para o texto das placas acompanhar.
    fn map_scale(&self, size: Size) -> f32 {
        self.map(size).props
    }
}

impl<Message> canvas::Program<Message> for Notes<Message> {
    type State = Option<GardenTouch>;

    fn update(
        &self,
        hovered: &mut Option<GardenTouch>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let under = || {
            let point = cursor.position_in(bounds)?;
            self.garden
                .map(bounds.size())
                .touch(&self.garden.view, point)
        };
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let now = under();
                (now != *hovered).then(|| {
                    *hovered = now;
                    canvas::Action::request_redraw()
                })
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                under().map(|touch| canvas::Action::publish((self.on_touch)(touch)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        hovered: &Option<GardenTouch>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let map = self.garden.map(bounds.size());
        let mut frame = Frame::new(renderer, bounds.size());
        for label in &map.labels {
            self.draw_label(&mut frame, label);
        }
        let mut layers = vec![frame.into_geometry()];
        if let Some(GardenTouch::Plant(id)) = hovered
            && let Some(spot) = map.spots().find(|spot| spot.plant.id == *id)
        {
            let mut frame = Frame::new(renderer, bounds.size());
            self.draw_hint(&mut frame, spot);
            layers.push(frame.into_geometry());
        }
        layers
    }

    fn mouse_interaction(
        &self,
        hovered: &Option<GardenTouch>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if hovered.is_some() && cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// A cena do Jardim ocupando todo o espaço; `companion` é o pet, quando aparece aqui.
#[must_use]
pub fn view_garden<'a, Message: 'a>(
    view: GardenView,
    companion: Option<PetLook>,
    animated: bool,
    on_touch: fn(GardenTouch) -> Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let garden = Rc::new(Garden {
        view,
        theme,
        companion,
        animated,
    });
    Stack::new()
        .push(filling(Backdrop(Rc::clone(&garden))))
        .push(filling(Front(Rc::clone(&garden))))
        .push(filling(Notes { garden, on_touch }))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn filling<'a, Message: 'a>(program: impl canvas::Program<Message> + 'a) -> Element<'a, Message> {
    Canvas::new(program)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn plant_handle(light: GardenLight, look: (Species, Stage), ghost: Option<Color>) -> svg::Handle {
    drawn(("plant", light, look, ghost.map(Color::into_rgba8)), || {
        lone_plant(light, look, ghost.map(hex).as_deref())
    })
}

/// Uma planta sozinha na altura dada; com `ghost`, só a silhueta nessa cor.
#[must_use]
pub fn view_plant<'a, Message: 'a>(
    light: GardenLight,
    look: (Species, Stage),
    ghost: Option<Color>,
    height: f32,
) -> Element<'a, Message> {
    svg(plant_handle(light, look, ghost))
        .width(Length::Fixed(height * PLANT_FRAME[2] / PLANT_FRAME[3]))
        .height(Length::Fixed(height))
        .into()
}

enum Picture {
    Portrait(Species, Stage),
    Patio(Vec<(Species, Stage)>, Option<Ornament>),
    Ornament(Option<Ornament>),
}

struct Framed {
    picture: Picture,
    light: GardenLight,
    behind: Color,
}

impl<Message> canvas::Program<Message> for Framed {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = (bounds.width.round(), bounds.height.round());
        let place = (
            self.light,
            [size.0.to_bits(), size.1.to_bits()],
            self.behind.into_rgba8(),
        );
        let behind = hex(self.behind);
        let corners = (RADIUS_CHIP, behind.as_str());
        let art = match &self.picture {
            Picture::Portrait(species, stage) => drawn(("portrait", species, stage, place), || {
                portrait(self.light, (*species, *stage), size, corners)
            }),
            Picture::Patio(plants, ornament) => drawn(("patio", plants, ornament, place), || {
                patio(self.light, (plants, *ornament), size, corners)
            }),
            Picture::Ornament(ornament) => drawn(("ornament", ornament, place), || {
                ornament_scene(self.light, *ornament, size, corners)
            }),
        };
        let mut frame = Frame::new(renderer, bounds.size());
        frame.draw_svg(Rectangle::with_size(bounds.size()), &art);
        vec![frame.into_geometry()]
    }
}

/// Retrato de uma planta com céu ao fundo, ocupando o espaço; `behind` é a cor em volta.
///
/// As raras e as lendárias, quando plenas, têm um cenário só delas, que `mood` movimenta.
#[must_use]
pub fn view_plant_portrait<'a, Message: 'a>(
    light: GardenLight,
    (species, stage): (Species, Stage),
    mood: FloraMood,
    behind: Color,
) -> Element<'a, Message> {
    if let Some(scene) = view_flora((species, stage), mood, behind) {
        return scene;
    }
    filling(Framed {
        picture: Picture::Portrait(species, stage),
        light,
        behind,
    })
}

/// O enfeite em uso num pedaço de gramado, ocupando o espaço.
#[must_use]
pub fn view_ornament_scene<'a, Message: 'a>(
    light: GardenLight,
    ornament: Option<Ornament>,
    behind: Color,
) -> Element<'a, Message> {
    filling(Framed {
        picture: Picture::Ornament(ornament),
        light,
        behind,
    })
}

/// Um enfeite sozinho; `opacity` menor que um mostra o que ainda não foi ganho.
#[must_use]
pub fn view_ornament<'a, Message: 'a>(
    ornament: Ornament,
    side: f32,
    opacity: f32,
) -> Element<'a, Message> {
    svg(drawn(("lone", ornament), || lone_ornament(ornament)))
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .opacity(opacity)
        .into()
}

/// Seis canteiros do jardim, para o cartão da Início.
#[must_use]
pub fn view_patio<'a, Message: 'a>(
    light: GardenLight,
    plants: Vec<(Species, Stage)>,
    ornament: Option<Ornament>,
    behind: Color,
) -> Element<'a, Message> {
    filling(Framed {
        picture: Picture::Patio(plants, ornament),
        light,
        behind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant(id: usize) -> BedPlant {
        BedPlant {
            id,
            species: Species::Ipe,
            stage: Stage::Formed,
            tag: None,
            hint: Default::default(),
        }
    }

    fn view(span: GardenSpan, beds: usize, per_bed: usize) -> GardenView {
        let garden_bed = |bed: usize| GardenBed {
            plants: (0..per_bed).map(|i| plant(bed * per_bed + i)).collect(),
            label: Some(["qua 23 · 1 h".to_string(), "qua 23".to_string()]),
            ..GardenBed::default()
        };
        GardenView {
            span,
            beds: (0..beds).map(garden_bed).collect(),
            nursery: Vec::new(),
            selected: None,
            follow: false,
            light: GardenLight::at(14, 12, ThemeMode::Light),
            ornament: None,
        }
    }

    const SPANS: [(GardenSpan, usize, usize); 4] = [
        (GardenSpan::Day, 12, 1),
        (GardenSpan::Week, 7, 8),
        (GardenSpan::Month, 35, 4),
        (GardenSpan::Year, 12, 16),
    ];

    #[test]
    fn every_plant_stays_inside_the_scene() {
        for (span, beds, per_bed) in SPANS {
            for size in [(980.0, 500.0), (1474.0, 795.0), (2080.0, 1150.0)] {
                let map = Map::new(&view(span, beds, per_bed), size);
                assert_eq!(map.spots().count(), beds * per_bed);
                for spot in map.spots() {
                    let (x, y) = spot.center;
                    assert!((0.0..size.0).contains(&x), "{span:?} {size:?} x={x}");
                    assert!((0.0..size.1).contains(&y), "{span:?} {size:?} y={y}");
                }
            }
        }
    }

    #[test]
    fn touching_the_foot_of_a_plant_finds_it() {
        for (span, beds, per_bed) in SPANS {
            let garden = view(span, beds, per_bed);
            let map = Map::new(&garden, (1474.0, 795.0));
            // A de mais à frente nunca está coberta.
            let front = map.spots().last().map(|spot| (spot.plant.id, spot.center));
            let Some((id, (x, y))) = front else {
                unreachable!("há plantas em todos os períodos")
            };
            let touch = map.touch(&garden, Point::new(x, y));
            assert_eq!(touch, Some(GardenTouch::Plant(id)), "{span:?}");
        }
    }

    #[test]
    fn the_scene_is_a_balanced_document() {
        let garden = view(GardenSpan::Year, 12, 16);
        let map = Map::new(&garden, (1474.0, 795.0));
        let theme =
            EstudyTheme::resolve(crate::theme::ThemePreset::OlivaOrganico, ThemeMode::Light);
        let art = scenery(
            garden.light,
            (1474.0, 795.0),
            1.0,
            (&[Species::Rose], None),
            &beds_art(&map, false, theme),
            (16.0, &hex(theme.bg)),
        );
        assert_eq!(art.matches("<g ").count(), art.matches("</g>").count());
        assert!(art.len() < 3 * 1024 * 1024, "pesa {}", art.len());
    }
}
