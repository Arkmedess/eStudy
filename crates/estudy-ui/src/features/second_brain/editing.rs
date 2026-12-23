//! Escrita da nota: marcas da barra, ligações sugeridas e destaque das marcas.

use std::ops::Range;
use std::sync::Arc;

use estudy_domain::{LineKind, SpanStyle, line_mark, note_lines, open_link};
use estudy_ui_kit::{EstudyTheme, FONT_MONO, FONT_SANS_SEMIBOLD, FONT_SERIF_ITALIC};
use iced::advanced::text::highlighter::{Format, Highlighter};
use iced::widget::text_editor::{Action, Content, Edit, Motion};
use iced::{Color, Font};

/// Marca que a barra de escrita insere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteMark {
    /// `## `.
    Heading,
    /// `**texto**`.
    Bold,
    /// `*texto*`.
    Italic,
    /// `- `.
    Bullet,
    /// `- [ ] `.
    Task,
    /// `> `.
    Quote,
    /// `` `texto` ``.
    Code,
    /// `[[`.
    Link,
}

impl NoteMark {
    /// Marcas na ordem da barra, com o nome exibido.
    pub(super) const BAR: [(Self, &'static str); 8] = [
        (Self::Heading, "Título"),
        (Self::Bold, "Negrito"),
        (Self::Italic, "Itálico"),
        (Self::Bullet, "Lista"),
        (Self::Task, "Tarefa"),
        (Self::Quote, "Citação"),
        (Self::Code, "Fórmula"),
        (Self::Link, "Ligar nota"),
    ];
}

/// Põe a marca no cursor: no começo da linha, ou em volta da seleção.
pub(super) fn insert_mark(content: &mut Content, mark: NoteMark) {
    match mark {
        NoteMark::Heading => start_line(content, "## "),
        NoteMark::Bullet => start_line(content, "- "),
        NoteMark::Task => start_line(content, "- [ ] "),
        NoteMark::Quote => start_line(content, "> "),
        NoteMark::Bold => wrap(content, "**"),
        NoteMark::Italic => wrap(content, "*"),
        NoteMark::Code => wrap(content, "`"),
        NoteMark::Link => paste(content, "[["),
    }
}

fn paste(content: &mut Content, text: &str) {
    content.perform(Action::Edit(Edit::Paste(Arc::new(text.to_string()))));
}

fn start_line(content: &mut Content, mark: &str) {
    content.perform(Action::Move(Motion::Home));
    paste(content, mark);
    content.perform(Action::Move(Motion::End));
}

fn wrap(content: &mut Content, mark: &str) {
    let chosen = content.selection().unwrap_or_default();
    paste(content, &format!("{mark}{chosen}{mark}"));
    if chosen.is_empty() {
        for _ in mark.chars() {
            content.perform(Action::Move(Motion::Left));
        }
    }
}

/// O que já foi digitado depois de um `[[` ainda aberto.
pub(super) fn typed_link(content: &Content) -> Option<String> {
    let at = content.cursor().position;
    let line = content.line(at.line)?;
    open_link(line.text.get(..at.column)?).map(str::to_string)
}

/// Troca o que foi digitado pelo nome inteiro e fecha a ligação.
pub(super) fn complete_link(content: &mut Content, name: &str) {
    let Some(typed) = typed_link(content) else {
        return;
    };
    for _ in typed.chars() {
        content.perform(Action::Edit(Edit::Backspace));
    }
    paste(content, &format!("{name}]]"));
}

/// Cores das marcas; o texto comum segue a cor do editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MarkColors {
    mark: Color,
    link: Color,
}

impl MarkColors {
    pub(super) const fn of(theme: EstudyTheme) -> Self {
        Self {
            mark: theme.text_muted,
            link: theme.accent,
        }
    }
}

/// Apaga as marcas e realça o texto delas durante a escrita.
pub(super) struct MarkHighlighter {
    colors: MarkColors,
    line: usize,
}

impl MarkHighlighter {
    fn formats(&self, line: &str) -> Vec<(Range<usize>, Format<Font>)> {
        let format = |color, font| Format { color, font };
        let mark = format(Some(self.colors.mark), None);
        let mut at = line_mark(line);
        let Some(parsed) = note_lines(line).pop() else {
            return Vec::new();
        };
        let mut found = vec![(0..at, mark)];
        let heading = matches!(parsed.kind, LineKind::Heading(_));
        for span in parsed.spans {
            let Some(offset) = line[at..].find(&span.text) else {
                break;
            };
            let (start, end) = (at + offset, at + offset + span.text.len());
            let (style, close) = match span.style {
                SpanStyle::Plain if heading => (format(None, Some(FONT_SANS_SEMIBOLD)), 0),
                SpanStyle::Plain => (format(None, None), 0),
                SpanStyle::Bold => (format(None, Some(FONT_SANS_SEMIBOLD)), 2),
                SpanStyle::Italic => (format(None, Some(FONT_SERIF_ITALIC)), 1),
                SpanStyle::Code => (format(None, Some(FONT_MONO)), 1),
                SpanStyle::Link => (format(Some(self.colors.link), Some(FONT_SANS_SEMIBOLD)), 2),
                SpanStyle::Day => (format(Some(self.colors.link), Some(FONT_SANS_SEMIBOLD)), 0),
            };
            found.push((at..start, mark));
            found.push((start..end, style));
            at = (end + close).min(line.len());
            found.push((end..at, mark));
        }
        found.retain(|(range, _)| !range.is_empty());
        found
    }
}

impl Highlighter for MarkHighlighter {
    type Settings = MarkColors;
    type Highlight = Format<Font>;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Self::Highlight)>;

    fn new(settings: &Self::Settings) -> Self {
        Self {
            colors: *settings,
            line: 0,
        }
    }

    fn update(&mut self, new_settings: &Self::Settings) {
        self.colors = *new_settings;
        self.line = 0;
    }

    fn change_line(&mut self, line: usize) {
        self.line = self.line.min(line);
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        self.line += 1;
        self.formats(line).into_iter()
    }

    fn current_line(&self) -> usize {
        self.line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use estudy_ui_kit::{ThemeMode, ThemePreset};

    fn typed(text: &str) -> Content {
        let mut content = Content::with_text(text);
        content.perform(Action::Move(Motion::DocumentEnd));
        content
    }

    #[test]
    fn marks_go_to_the_start_of_the_line_or_around_the_choice() {
        let mut content = typed("um\ndois");
        insert_mark(&mut content, NoteMark::Task);
        assert_eq!(content.text().trim_end(), "um\n- [ ] dois");
        content.perform(Action::SelectWord);
        insert_mark(&mut content, NoteMark::Bold);
        assert_eq!(content.text().trim_end(), "um\n- [ ] **dois**");
    }

    #[test]
    fn a_suggestion_replaces_what_was_typed() {
        let mut content = typed("ação: ver [[pil");
        assert_eq!(typed_link(&content).as_deref(), Some("pil"));
        complete_link(&mut content, "Pilhas e filas");
        assert_eq!(content.text().trim_end(), "ação: ver [[Pilhas e filas]]");
        assert_eq!(typed_link(&content), None);
    }

    #[test]
    fn highlight_covers_valid_ranges_with_accents() {
        let colors = MarkColors::of(EstudyTheme::resolve(
            ThemePreset::OlivaOrganico,
            ThemeMode::Light,
        ));
        let highlighter = MarkHighlighter::new(&colors);
        for line in ["## Não é **água** [[ação]]", "  - [ ] `é` @sexta", "", "é"] {
            for (range, _) in highlighter.formats(line) {
                assert!(line.get(range).is_some_and(|text| !text.is_empty()));
            }
        }
    }
}
