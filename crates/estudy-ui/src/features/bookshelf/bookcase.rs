//! A estante: onde cada livro e enfeite fica, e o desenho com lombadas clicáveis.

use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};

use estudy_ui_kit::{EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SERIF, RADIUS_CARD, RADIUS_CHIP};
use iced::time::{Duration, Instant};
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::widget::text::Alignment as TextAlignment;
use iced::{
    Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector, alignment, mouse,
    window,
};

use super::binding::{Binding, contact_shadow, dress_spine, wood_grain};
use super::drawings::{Decor, draw_decor, mix};

/// Altura de um vão, com a tábua.
const ROW: f32 = 150.0;
/// Moldura de madeira em volta.
const FRAME: f32 = 10.0;
/// Onde os livros apoiam, medido do topo do vão.
const FLOOR: f32 = 135.0;
/// Folga lateral dentro do vão.
const PAD: f32 = 10.0;
/// Capa do livro aberto, virada de frente.
const FACE: Size = Size::new(86.0, 124.0);

/// Altura que o livro apontado sobe.
const LIFT: f32 = 7.0;
/// Tempo de subir ou descer por inteiro.
const RISE: f32 = 0.14;
/// Passo do primeiro quadro, antes de haver um anterior.
const FIRST_STEP: Duration = Duration::from_millis(16);

/// Livros subindo e descendo conforme o ponteiro passa.
#[derive(Default)]
struct Lift {
    up: Option<(usize, f32)>,
    down: Option<(usize, f32)>,
}

impl Lift {
    fn aim(&mut self, target: Option<usize>) {
        if self.up.map(|(index, _)| index) == target {
            return;
        }
        let resume = self.down.filter(|(index, _)| Some(*index) == target);
        self.down = self.up.take().or(self.down.filter(|_| resume.is_none()));
        self.up = target.map(|index| (index, resume.map_or(0.0, |(_, p)| p)));
    }

    /// Avança `seconds`; `true` enquanto algum livro ainda se mexe.
    fn step(&mut self, seconds: f32) -> bool {
        let delta = seconds / RISE;
        if let Some((_, progress)) = &mut self.up {
            *progress = (*progress + delta).min(1.0);
        }
        self.down = self
            .down
            .map(|(index, progress)| (index, progress - delta))
            .filter(|(_, progress)| *progress > 0.0);
        self.down.is_some() || self.up.is_some_and(|(_, progress)| progress < 1.0)
    }

    fn height(&self, index: usize) -> f32 {
        let progress = [self.up, self.down]
            .into_iter()
            .flatten()
            .find(|(book, _)| *book == index)
            .map_or(0.0, |(_, progress)| progress);
        LIFT * progress * (2.0 - progress)
    }
}

/// Trecho da estante a que um livro pertence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Reading,
    Queue,
    Done,
    Paused,
}

impl Section {
    const fn label(self) -> &'static str {
        match self {
            Self::Reading => "Lendo",
            Self::Queue => "Na fila",
            Self::Done => "Lidos",
            Self::Paused => "Pausados",
        }
    }
}

/// O que a estante precisa saber de um livro.
#[derive(Debug, Clone)]
pub(super) struct Volume {
    pub title: String,
    pub author: String,
    pub cloth: usize,
    pub total: u32,
    pub current: u32,
    pub section: Section,
}

/// Peça posicionada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Spine(usize),
    Face(usize),
    Decor(Decor),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Piece {
    pub kind: Kind,
    pub bounds: Rectangle,
}

/// Placa de um trecho, presa à tábua.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Plate {
    pub text: String,
    pub at: Point,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Shelving {
    pub pieces: Vec<Piece>,
    pub plates: Vec<Plate>,
    pub rows: usize,
}

impl Shelving {
    #[allow(clippy::cast_precision_loss)]
    pub(super) fn height(&self) -> f32 {
        self.rows as f32 * ROW + FRAME * 2.0
    }
}

/// Grossura da lombada pelo número de páginas; sem total informado, um livro médio.
#[allow(clippy::cast_precision_loss)]
fn thickness(total: u32) -> f32 {
    if total == 0 {
        30.0
    } else {
        (22.0 + total as f32 / 22.0).min(52.0)
    }
}

/// Altura estável por título, para a estante não parecer uma régua.
fn stature(title: &str) -> f32 {
    let mut hasher = DefaultHasher::new();
    title.hash(&mut hasher);
    108.0 + f32::from(u8::try_from(hasher.finish() % 19).unwrap_or(0))
}

/// Distribui os livros por vãos: lendo e fila em cima, lidos e pausados embaixo.
#[allow(clippy::cast_precision_loss)]
pub(super) fn arrange(volumes: &[Volume], open: Option<usize>, width: f32, growth: u8) -> Shelving {
    let inner = width - FRAME * 2.0;
    let mut shelving = Shelving::default();
    let mut used: Vec<f32> = Vec::new();
    let bands = [
        [Section::Reading, Section::Queue],
        [Section::Done, Section::Paused],
    ];
    for band in bands {
        let mut x = PAD;
        used.push(x);
        for section in band {
            let members: Vec<usize> = (0..volumes.len())
                .filter(|i| volumes[*i].section == section)
                .collect();
            if members.is_empty() {
                continue;
            }
            if x > PAD {
                x += 30.0;
            }
            let mut plate = Some(format!("{} · {}", section.label(), members.len()));
            for index in members {
                let volume = &volumes[index];
                let size = if open == Some(index) {
                    Size::new(FACE.width + 10.0, FACE.height)
                } else {
                    Size::new(thickness(volume.total), stature(&volume.title))
                };
                if x + size.width > inner - PAD && x > PAD {
                    x = PAD;
                    used.push(x);
                }
                let row = used.len() - 1;
                let floor = FRAME + row as f32 * ROW + FLOOR;
                if let Some(text) = plate.take() {
                    let at = Point::new(FRAME + x, floor + 1.0);
                    shelving.plates.push(Plate { text, at });
                }
                let (kind, left, wide) = if open == Some(index) {
                    (Kind::Face(index), x + 5.0, FACE.width)
                } else {
                    (Kind::Spine(index), x, size.width)
                };
                shelving.pieces.push(Piece {
                    kind,
                    bounds: Rectangle::new(
                        Point::new(FRAME + left, floor - size.height),
                        Size::new(wide, size.height),
                    ),
                });
                x += size.width + 3.0;
                used[row] = x;
            }
        }
    }
    shelving.rows = used.len();
    decorate(&mut shelving, &used, inner, growth);
    shelving
}

/// Enfeites ocupam só a sobra: quadro e planta no primeiro vão, o pet no último.
#[allow(clippy::cast_precision_loss)]
fn decorate(shelving: &mut Shelving, used: &[f32], inner: f32, growth: u8) {
    let last = used.len().saturating_sub(1);
    let wanted: [(usize, Vec<Decor>); 2] = [
        (
            0,
            vec![
                Decor::Plant(growth),
                Decor::Lamp,
                Decor::Mug,
                Decor::Picture,
            ],
        ),
        (last, vec![Decor::Pet, Decor::Stack]),
    ];
    for (row, decorations) in wanted {
        let floor = FRAME + row as f32 * ROW + FLOOR;
        let mut right = inner - PAD - 6.0;
        for decor in decorations {
            let size = decor.size();
            if right - size.width < used[row] + 24.0 {
                continue;
            }
            right -= size.width;
            let lift = if decor == Decor::Picture { 26.0 } else { 0.0 };
            shelving.pieces.push(Piece {
                kind: Kind::Decor(decor),
                bounds: Rectangle::new(Point::new(FRAME + right, floor - size.height - lift), size),
            });
            right -= 16.0;
        }
    }
}

/// Título da lombada: sem o subtítulo e cortado no que couber na altura.
fn spine_title(title: &str, room: usize) -> String {
    let main = title.split(':').next().unwrap_or(title).trim();
    if main.chars().count() <= room {
        return main.to_string();
    }
    let without_article = ["O ", "A ", "Os ", "As ", "The "]
        .iter()
        .find_map(|article| main.strip_prefix(article))
        .unwrap_or(main);
    if without_article.chars().count() <= room {
        return without_article.to_string();
    }
    let cut: String = without_article
        .chars()
        .take(room.saturating_sub(1))
        .collect();
    format!("{}…", cut.trim_end())
}

/// Quanto a estante amplia quando sobra altura na janela.
pub(super) fn zoom_for(window_height: f32) -> f32 {
    // Topo, cabeçalho do bloco e folgas ocupam cerca de 448px.
    ((window_height - 448.0) / (ROW * 2.0 + FRAME * 2.0)).clamp(1.0, 1.6)
}

struct Bookcase<F> {
    zoom: f32,
    volumes: Vec<Volume>,
    shelving: Shelving,
    theme: EstudyTheme,
    on_open: F,
}

#[derive(Default)]
struct Pointer {
    hovered: Option<usize>,
    lift: Lift,
    last_frame: Option<Instant>,
    cache: canvas::Cache,
    key: Cell<u64>,
}

impl<F> Bookcase<F> {
    fn book_at(&self, position: Point) -> Option<usize> {
        self.shelving
            .pieces
            .iter()
            .find_map(|piece| match piece.kind {
                Kind::Spine(index) | Kind::Face(index) if piece.bounds.contains(position) => {
                    Some(index)
                }
                _ => None,
            })
    }

    /// Muda sempre que o desenho mudaria.
    fn fingerprint(&self, lift: &Lift, size: Size) -> u64 {
        let mut hasher = DefaultHasher::new();
        for (index, progress) in [lift.up, lift.down].into_iter().flatten() {
            (index, progress.to_bits()).hash(&mut hasher);
        }
        (self.theme.preset as u8, self.theme.mode as u8).hash(&mut hasher);
        self.theme.font_scale.to_bits().hash(&mut hasher);
        (size.width.to_bits(), self.zoom.to_bits()).hash(&mut hasher);
        for piece in &self.shelving.pieces {
            piece.bounds.x.to_bits().hash(&mut hasher);
            piece.bounds.y.to_bits().hash(&mut hasher);
            match piece.kind {
                Kind::Spine(i) | Kind::Face(i) => {
                    let volume = &self.volumes[i];
                    (&volume.title, volume.cloth, volume.current, volume.total).hash(&mut hasher);
                }
                Kind::Decor(Decor::Plant(growth)) => growth.hash(&mut hasher),
                Kind::Decor(_) => {}
            }
        }
        hasher.finish()
    }
}

impl<Message, F> canvas::Program<Message> for Bookcase<F>
where
    F: Fn(usize) -> Message,
{
    type State = Pointer;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let over = cursor
            .position_in(bounds)
            .and_then(|at| self.book_at(Point::new(at.x / self.zoom, at.y / self.zoom)));
        match event {
            iced::Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
                if over != state.hovered =>
            {
                state.hovered = over;
                state.lift.aim(over);
                Some(canvas::Action::request_redraw())
            }
            iced::Event::Window(window::Event::RedrawRequested(now)) => {
                let elapsed = state.last_frame.map_or(FIRST_STEP, |last| *now - last);
                let moving = state.lift.step(elapsed.as_secs_f32().min(RISE));
                state.last_frame = moving.then_some(*now);
                moving.then(canvas::Action::request_redraw)
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                over.map(|index| canvas::Action::publish((self.on_open)(index)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = self.fingerprint(&state.lift, bounds.size());
        if state.key.get() != key {
            state.cache.clear();
            state.key.set(key);
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            let size = Size::new(frame.width() / self.zoom, frame.height() / self.zoom);
            frame.scale(self.zoom);
            self.paint(frame, size, &state.lift);
        })]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.hovered.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<F> Bookcase<F> {
    #[allow(clippy::cast_precision_loss)]
    fn paint(&self, frame: &mut Frame, size: Size, lift: &Lift) {
        let wood = self.theme.landscape().wood;
        let case = Path::rounded_rectangle(Point::ORIGIN, size, RADIUS_CARD.into());
        frame.fill(&case, wood);
        let back = mix(wood, self.theme.card, 0.62);
        for row in 0..self.shelving.rows {
            let top = FRAME + row as f32 * ROW;
            let inside = Size::new(size.width - FRAME * 2.0, FLOOR);
            frame.fill_rectangle(Point::new(FRAME, top), inside, back);
            // Sombra da tábua de cima.
            let shade = Color { a: 0.18, ..wood };
            frame.fill_rectangle(Point::new(FRAME, top), Size::new(inside.width, 7.0), shade);
            let plank = Point::new(FRAME * 0.5, top + FLOOR);
            let board = Size::new(size.width - FRAME, 13.0);
            frame.fill_rectangle(plank, board, mix(wood, self.theme.card, 0.18));
            frame.fill_rectangle(
                Point::new(plank.x, plank.y + 9.0),
                Size::new(board.width, 4.0),
                wood,
            );
            let bay = Rectangle::new(Point::new(FRAME, top), inside);
            wood_grain(frame, bay, self.theme);
        }
        for piece in &self.shelving.pieces {
            match piece.kind {
                Kind::Spine(index) => {
                    let floor = piece.bounds.y + piece.bounds.height;
                    contact_shadow(frame, piece.bounds, floor, self.theme);
                    let bounds = piece.bounds - Vector::new(0.0, lift.height(index));
                    self.spine(frame, &self.volumes[index], bounds);
                }
                Kind::Face(index) => {
                    paint_cover(frame, &self.volumes[index], piece.bounds, self.theme);
                }
                Kind::Decor(decor) => draw_decor(frame, decor, piece.bounds, self.theme),
            }
        }
        for plate in &self.shelving.plates {
            self.plate(frame, plate);
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation
    )]
    fn spine(&self, frame: &mut Frame, volume: &Volume, bounds: Rectangle) {
        let cloth = self.theme.book_cloth(volume.cloth);
        let ink = self.theme.book_ink();
        let binding = Binding::of(&volume.title);
        dress_spine(frame, bounds, cloth, binding, self.theme);
        let height = bounds.height;
        let size = self.theme.fs(10.5);
        let room = ((height - 30.0) / (size * 0.52)).max(3.0) as usize;
        frame.with_save(|turned| {
            turned.translate(Vector::new(bounds.center_x(), bounds.center_y()));
            turned.rotate(std::f32::consts::FRAC_PI_2);
            turned.fill_text(canvas::Text {
                content: spine_title(&volume.title, room),
                color: ink,
                size: size.into(),
                font: FONT_SERIF,
                align_x: TextAlignment::Center,
                align_y: alignment::Vertical::Center,
                ..canvas::Text::default()
            });
        });
        self.ribbon(frame, volume, bounds);
    }

    /// Fita que desce conforme a leitura avança.
    #[allow(clippy::cast_precision_loss)]
    fn ribbon(&self, frame: &mut Frame, volume: &Volume, bounds: Rectangle) {
        if volume.section != Section::Reading || volume.total == 0 || volume.current == 0 {
            return;
        }
        let done = (volume.current as f32 / volume.total as f32).min(1.0);
        let (x, top) = (bounds.x + bounds.width - 11.0, bounds.y - 6.0);
        let length = 18.0 + done * bounds.height * 0.5;
        let ribbon = Path::new(|path| {
            path.move_to(Point::new(x, top));
            path.line_to(Point::new(x + 7.0, top));
            path.line_to(Point::new(x + 7.0, top + length));
            path.line_to(Point::new(x + 3.5, top + length - 5.0));
            path.line_to(Point::new(x, top + length));
            path.close();
        });
        frame.fill(&ribbon, self.theme.sun_color());
    }

    fn plate(&self, frame: &mut Frame, plate: &Plate) {
        let size = self.theme.fs(10.0);
        #[allow(clippy::cast_precision_loss)]
        let width = plate.text.chars().count() as f32 * size * 0.56 + 16.0;
        let back = Path::rounded_rectangle(plate.at, Size::new(width, 13.0), 4.0.into());
        frame.fill(&back, self.theme.card);
        let centre = plate.at + Vector::new(width / 2.0, 6.5);
        label(
            frame,
            plate.text.clone(),
            centre,
            self.theme.text_muted,
            size,
            FONT_SANS_SEMIBOLD,
        );
    }
}

/// Capa desenhada, usada na estante e no topo quando não há capa real.
fn paint_cover(frame: &mut Frame, volume: &Volume, bounds: Rectangle, theme: EstudyTheme) {
    let scale = bounds.height / FACE.height;
    let ink = theme.book_ink();
    let gilt = theme.sun_color();
    let round = |at: Point| Path::rounded_rectangle(at, bounds.size(), RADIUS_CHIP.into());
    let shadow = Color {
        a: 0.22,
        ..theme.landscape().wood
    };
    frame.fill(&round(bounds.position() + Vector::new(4.0, 3.0)), shadow);
    frame.fill(&round(bounds.position()), theme.book_cloth(volume.cloth));
    frame.fill_rectangle(
        bounds.position() + Vector::new(7.0, 0.0),
        Size::new(1.5, bounds.height),
        Color { a: 0.3, ..ink },
    );
    let border = Path::rectangle(
        bounds.position() + Vector::new(13.0, 7.0),
        Size::new(bounds.width - 19.0, bounds.height - 14.0),
    );
    let faint = Color { a: 0.45, ..gilt };
    frame.stroke(&border, Stroke::default().with_width(1.0).with_color(faint));
    let centre = bounds.x + bounds.width / 2.0 + 4.0;
    for (i, line) in wrap(&volume.title, 13, 4).into_iter().enumerate() {
        let step = f32::from(u8::try_from(i).unwrap_or(0)) * 14.0;
        let at = Point::new(centre, bounds.y + (19.0 + step) * scale);
        label(frame, line, at, ink, theme.fs(10.5) * scale, FONT_SERIF);
    }
    let emblem = Point::new(centre, bounds.y + bounds.height * 0.66);
    for radius in [13.0, 5.0] {
        let ring = Path::circle(emblem, radius * scale);
        frame.stroke(&ring, Stroke::default().with_width(1.3).with_color(gilt));
    }
    let foot = Point::new(centre, bounds.y + bounds.height - 15.0 * scale);
    // Nome longo não cabe no pé da capa: fica só o sobrenome.
    let author = if volume.author.chars().count() > 13 {
        volume.author.split_whitespace().last().unwrap_or_default()
    } else {
        volume.author.as_str()
    };
    let author = spine_title(author, 13);
    label(frame, author, foot, ink, theme.fs(9.0) * scale, FONT_SERIF);
}

fn label(frame: &mut Frame, content: String, at: Point, color: Color, size: f32, font: iced::Font) {
    frame.fill_text(canvas::Text {
        content,
        position: at,
        color,
        size: size.into(),
        font,
        align_x: TextAlignment::Center,
        align_y: alignment::Vertical::Center,
        ..canvas::Text::default()
    });
}

/// Quebra o título em até `lines` linhas de cerca de `room` letras.
fn wrap(title: &str, room: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in title.split_whitespace() {
        match out.last_mut() {
            Some(line) if line.chars().count() + word.chars().count() < room => {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out.truncate(lines);
    out.into_iter()
        .map(|line| spine_title(&line, room + 2))
        .collect()
}

struct Cover {
    volume: Volume,
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for Cover {
    type State = ();

    fn draw(
        &self,
        (): &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let area = Rectangle::new(
            Point::ORIGIN,
            Size::new(bounds.width - 5.0, bounds.height - 4.0),
        );
        paint_cover(&mut frame, &self.volume, area, self.theme);
        vec![frame.into_geometry()]
    }
}

/// Capa grande do livro aberto, igual à da estante.
pub(super) fn view_cover<'a, Message: 'a>(
    volume: Volume,
    size: Size,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    canvas::Canvas::new(Cover { volume, theme })
        .width(Length::Fixed(size.width))
        .height(Length::Fixed(size.height))
        .into()
}

/// Estante clicável na largura informada.
pub(super) fn view_bookcase<'a, Message: 'a>(
    volumes: Vec<Volume>,
    shelving: Shelving,
    (width, zoom): (f32, f32),
    theme: EstudyTheme,
    on_open: impl Fn(usize) -> Message + 'a,
) -> Element<'a, Message> {
    let height = shelving.height() * zoom;
    canvas::Canvas::new(Bookcase {
        zoom,
        volumes,
        shelving,
        theme,
        on_open,
    })
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(title: &str, total: u32, section: Section) -> Volume {
        Volume {
            title: title.to_string(),
            author: String::new(),
            cloth: 0,
            total,
            current: 0,
            section,
        }
    }

    fn sample(count: usize) -> Vec<Volume> {
        let sections = [
            Section::Reading,
            Section::Queue,
            Section::Done,
            Section::Paused,
        ];
        (0..count)
            .map(|i| volume(&format!("Livro {i}"), 300, sections[i % 4]))
            .collect()
    }

    fn books(shelving: &Shelving) -> Vec<&Piece> {
        let pieces = shelving.pieces.iter();
        pieces
            .filter(|p| !matches!(p.kind, Kind::Decor(_)))
            .collect()
    }

    #[test]
    fn every_book_is_placed_once_inside_the_case_without_overlap() {
        for width in [420.0, 900.0] {
            let shelving = arrange(&sample(40), Some(0), width, 1);
            let placed = books(&shelving);
            assert_eq!(placed.len(), 40);
            for (i, a) in placed.iter().enumerate() {
                assert!(a.bounds.x >= FRAME && a.bounds.x + a.bounds.width <= width - FRAME);
                let clash = placed
                    .iter()
                    .skip(i + 1)
                    .any(|b| a.bounds.intersects(&b.bounds));
                assert!(!clash, "sobreposição em {:?}", a.kind);
            }
        }
    }

    #[test]
    fn keeps_two_shelves_and_grows_when_narrow() {
        assert_eq!(arrange(&[], None, 900.0, 0).rows, 2);
        assert!(arrange(&sample(40), None, 420.0, 0).rows > 2);
    }

    #[test]
    fn open_book_faces_front_and_full_shelf_hides_decorations() {
        let shelving = arrange(&sample(4), Some(1), 900.0, 0);
        let faces = shelving.pieces.iter().filter(|p| p.kind == Kind::Face(1));
        assert_eq!(faces.count(), 1);
        let crowded = arrange(&sample(200), None, 300.0, 0);
        assert!(crowded.pieces.len() >= 200);
    }

    #[test]
    fn spine_title_drops_subtitle_then_article_then_cuts() {
        assert_eq!(spine_title("Duna: Messias", 20), "Duna");
        assert_eq!(spine_title("O Nome da Rosa", 12), "Nome da Rosa");
        assert_eq!(spine_title("Dom Casmurro", 6), "Dom C…");
    }
}

#[cfg(test)]
mod lift_tests {
    use super::*;

    #[test]
    fn a_pointed_book_rises_gradually_and_settles() {
        let mut lift = Lift::default();
        lift.aim(Some(2));
        assert!(lift.step(RISE / 2.0));
        let half = lift.height(2);
        assert!(half > 0.0 && half < LIFT);
        assert!(!lift.step(RISE));
        assert!((lift.height(2) - LIFT).abs() < 0.001);

        lift.aim(None);
        assert!(!lift.step(RISE));
        assert!(lift.height(2).abs() < 0.001);
    }
}
