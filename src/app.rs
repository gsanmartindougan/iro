use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Task};
use serde::Deserialize;

const INK: Color = Color::from_rgb8(27, 54, 68);
const MUTED: Color = Color::from_rgb8(93, 78, 103);
const AMBER: Color = Color::from_rgb8(255, 184, 82);
const TEAL: Color = Color::from_rgb8(52, 0, 89);
const BORDER: Color = Color::from_rgb8(191, 171, 204);
const BACKGROUND: Color = Color::from_rgb8(250, 247, 251);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

fn tr(language: Language, spanish: &'static str, english: &'static str) -> &'static str {
    match language {
        Language::Spanish => spanish,
        Language::English => english,
    }
}

#[derive(Debug, Clone, Deserialize)]
struct SourceData {
    colors: Vec<SourceColor>,
}

#[derive(Debug, Clone, Deserialize)]
struct SourceColor {
    name: String,
    hex: String,
    combinations: Vec<usize>,
}

#[derive(Debug, Clone)]
struct PaletteColor {
    name: String,
    hex: String,
}

#[derive(Debug, Clone)]
struct Palette {
    number: usize,
    colors: Vec<PaletteColor>,
}

fn load_palettes() -> Vec<Palette> {
    let source: SourceData = serde_json::from_str(include_str!("../assets/colors.json"))
        .expect("bundled colors.json must be valid");
    let mut palettes: Vec<_> = (1..=348)
        .map(|number| Palette { number, colors: Vec::new() })
        .collect();

    for color in source.colors {
        for number in color.combinations {
            if let Some(palette) = palettes.get_mut(number - 1) {
                palette.colors.push(PaletteColor { name: color.name.clone(), hex: color.hex.clone() });
            }
        }
    }
    palettes
}

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    Open(usize),
    Back,
    Copy(String),
    CopyPalette(usize),
    Scrolled(f32),
}

pub struct App {
    palettes: Vec<Palette>,
    query: String,
    selected: Option<usize>,
    copied: Option<String>,
    copied_palette: Option<usize>,
    scroll_id: iced::widget::Id,
    scroll_offset: f32,
    language: Language,
}

impl App {
    pub fn new() -> Self {
        Self::new_with_language(Language::Spanish)
    }

    pub fn new_with_language(language: Language) -> Self {
        Self { palettes: load_palettes(), query: String::new(), selected: None, copied: None, copied_palette: None, scroll_id: iced::widget::Id::unique(), scroll_offset: 0.0, language }
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Search(query) => self.query = query,
            Message::Open(index) => {
                self.selected = Some(index);
                self.copied = None;
            }
            Message::Back => {
                self.selected = None;
                self.copied = None;
                return iced::advanced::widget::operate(
                    iced::advanced::widget::operation::scrollable::scroll_to(
                        self.scroll_id.clone(),
                        scrollable::AbsoluteOffset { x: None, y: Some(self.scroll_offset) },
                    ),
                );
            }
            Message::Scrolled(offset) => self.scroll_offset = offset,
            Message::CopyPalette(index) => {
                let palette = &self.palettes[index];
                let json = serde_json::to_string_pretty(&serde_json::json!({
                    "name": format!("{} {:03}", tr(self.language, "COMBINACIÓN", "COMBINATION"), palette.number),
                    "colors": palette.colors.iter().map(|color| serde_json::json!({
                        "name": color.name,
                        "hex": color.hex,
                    })).collect::<Vec<_>>(),
                })).expect("palette JSON serialization cannot fail");
                self.copied_palette = Some(index);
                return iced::clipboard::write(json);
            }
            Message::Copy(hex) => {
                self.copied = Some(hex.clone());
                return iced::clipboard::write(hex);
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let header = row![
            container(text("色").size(20).color(INK))
                .width(38).height(38)
                .center_x(Length::Fixed(38.0)).center_y(Length::Fixed(38.0))
                .style(|_| container::Style {
                    background: Some(Background::Color(AMBER)),
                    border: Border::default().rounded(9.0),
                    ..Default::default()
                }),
            column![
                text("IRO").size(16).color(INK),
                text(tr(self.language, "ÍNDICE DE PALETAS", "PALETTE INDEX")).size(10).color(MUTED)
            ].spacing(2)
        ].spacing(11).align_y(Alignment::Center);

        let page: Element<'_, Message> = if let Some(index) = self.selected {
            self.detail_view(index)
        } else {
            self.list_view()
        };

        container(column![header, page].spacing(14).padding(18))
            .width(Length::Fill).height(Length::Fill)
            .style(|_| container::Style { background: Some(Background::Color(BACKGROUND)), ..Default::default() })
            .into()
    }

    fn list_view(&self) -> Element<'_, Message> {
        let search = column![
            text(tr(self.language, "Buscar paletas", "Search palettes")).size(11).color(MUTED),
            text_input(
                tr(self.language, "Nombre de color, HEX o número", "Color name, HEX, or number"),
                &self.query,
            )
            .on_input(Message::Search).padding(11).size(13)
        ].spacing(4);
        let query = self.query.to_lowercase();
        let mut grid = column![].spacing(8);
        let mut pending_card: Option<Element<'_, Message>> = None;
        let mut any = false;

        for (index, palette) in self.palettes.iter().enumerate() {
            let matches = query.is_empty()
                || palette.number.to_string().contains(&query)
                || palette.colors.iter().any(|color| {
                    color.name.to_lowercase().contains(&query)
                        || color.hex.to_lowercase().contains(&query)
                });
            if !matches { continue; }
            any = true;

            let mut preview = row![].spacing(5);
            for color in &palette.colors { preview = preview.push(swatch(&color.hex, 28.0)); }
            let number = palette.number;
            let copied = self.copied_palette == Some(index);
            let open = button(column![
                text(format!("{} {:03}", tr(self.language, "COMBINACIÓN", "COMBINATION"), number)).size(10).color(MUTED),
                preview
            ].spacing(8))
                .width(Length::Fill).padding(10)
                .on_press(Message::Open(index))
                .style(|_, _| button::Style { background: None, text_color: INK, ..Default::default() });
            let copy = button(text(if copied { tr(self.language, "JSON copiado", "JSON copied") } else { tr(self.language, "Copiar JSON", "Copy JSON") }).size(10).color(TEAL))
                .padding([5, 10]).on_press(Message::CopyPalette(index))
                .style(|_, _| button::Style { background: None, text_color: TEAL, ..Default::default() });
            let card: Element<'_, Message> = container(column![open, row![iced::widget::Space::new().width(Length::Fill), copy]])
                .width(Length::Fill)
                .style(|_| container::Style {
                    background: Some(Background::Color(Color::WHITE)),
                    border: Border::default().rounded(9.0).width(1.0).color(BORDER),
                    ..Default::default()
                }).into();
            if let Some(left) = pending_card.take() {
                grid = grid.push(row![left, card].spacing(8));
            } else {
                pending_card = Some(card);
            }
        }

        if !any {
            grid = grid.push(container(text(tr(self.language, "No se encontraron paletas.", "No palettes found.")).size(13).color(MUTED)).padding(16));
        } else if let Some(card) = pending_card {
            grid = grid.push(row![card, iced::widget::Space::new().width(Length::Fill)].spacing(8));
        }

        column![
            search,
            scrollable(grid).id(self.scroll_id.clone()).on_scroll(|viewport| Message::Scrolled(viewport.absolute_offset().y)).height(Length::Fill),
            text(format!(
                "{} {} · 159 {}",
                self.palettes.len(),
                tr(self.language, "combinaciones", "combinations"),
                tr(self.language, "colores", "colors"),
            )).size(11).color(MUTED)
        ].spacing(12).into()
    }

    fn detail_view(&self, index: usize) -> Element<'_, Message> {
        let palette = &self.palettes[index];
        let back = button(text(tr(self.language, "‹  Todas las paletas", "‹  All palettes")).size(12).color(TEAL))
            .padding([5, 0]).on_press(Message::Back)
            .style(|_, _| button::Style { background: None, text_color: TEAL, ..Default::default() });

        let mut blocks = row![].spacing(4);
        for color in &palette.colors {
            blocks = blocks.push(
                container(iced::widget::Space::new())
                    .width(Length::FillPortion(1)).height(104)
                    .style({
                        let rgb = parse_hex(&color.hex);
                        move |_| container::Style {
                            background: Some(Background::Color(Color::from_rgb8(rgb.0, rgb.1, rgb.2))),
                            border: Border::default().rounded(6.0),
                            ..Default::default()
                        }
                    })
            );
        }
        let composition = container(blocks).padding(9).width(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::WHITE)),
                border: Border::default().rounded(10.0).width(1.0).color(BORDER),
                ..Default::default()
            });

        let mut color_grid = column![].spacing(8);
        let mut pending_color: Option<Element<'_, Message>> = None;
        for color in &palette.colors {
            let copied = self.copied.as_deref() == Some(color.hex.as_str());
            let copy = if copied {
                tr(self.language, "Copiado", "Copied")
            } else {
                tr(self.language, "Copiar HEX", "Copy HEX")
            };
            let tile: Element<'_, Message> = button(column![
                    swatch(&color.hex, 38.0),
                    text(&color.name).size(12).color(INK),
                    text(&color.hex).size(11).color(MUTED),
                    text(copy).size(11).color(INK)
                ].spacing(5))
                    .width(Length::Fill).padding(9)
                    .on_press(Message::Copy(color.hex.clone()))
                    .style(|_, _| button::Style {
                        background: Some(Background::Color(Color::WHITE)),
                        text_color: INK,
                        border: Border::default().rounded(9.0).width(1.0).color(BORDER),
                        ..Default::default()
                    }).into();
            if let Some(left) = pending_color.take() {
                color_grid = color_grid.push(row![left, tile].spacing(8));
            } else {
                pending_color = Some(tile);
            }
        }
        if let Some(tile) = pending_color {
            color_grid = color_grid.push(row![tile, iced::widget::Space::new().width(Length::Fill)].spacing(8));
        }

        column![
            back,
            text(format!("{} {:03}", tr(self.language, "Paleta", "Palette"), palette.number)).size(21).color(INK),
            text(format!("{} {}", palette.colors.len(), tr(self.language, "colores", "colors"))).size(12).color(MUTED),
            composition,
                text(tr(self.language, "Muestras de color", "Color swatches")).size(14).color(INK),
            color_grid
        ].spacing(12).into()
    }
}

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    ((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn swatch(hex: &str, size: f32) -> Element<'_, Message> {
    let rgb = parse_hex(hex);
    container(iced::widget::Space::new())
        .width(size).height(size)
        .style(move |_| container::Style {
            background: Some(Background::Color(Color::from_rgb8(rgb.0, rgb.1, rgb.2))),
            border: Border::default().rounded(6.0).width(1.0).color(BORDER),
            ..Default::default()
        }).into()
}
