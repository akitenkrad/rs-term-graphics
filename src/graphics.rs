//! Terminal image protocol detection and per-cell pixel size management.
//!
//! The detection never carries user-facing text: [`GraphicsReason`] is an enum and each game
//! attaches its own English/Japanese wording.

use std::fmt;
use std::io::{self, IsTerminal};
use std::time::Duration;

use image::{DynamicImage, Rgba, RgbaImage};
use ratatui_image::FontSize;
use ratatui_image::picker::cap_parser::QueryStdioOptions;
use ratatui_image::picker::{Capability, Picker, ProtocolType};

/// How long the `auto` query waits for the terminal to answer.
pub const QUERY_TIMEOUT: Duration = Duration::from_secs(2);

/// The image protocol the user asked for (`--graphics`). With the `clap` feature it derives `clap::ValueEnum`.
///
/// - `Auto`: query the terminal and pick the best protocol (off inside tmux/screen).
/// - `Kitty`: the kitty graphics protocol.
/// - `Sixel`: sixel.
/// - `Iterm2`: the iTerm2 inline image protocol.
/// - `Off`: never draw images.
///
/// The variants carry plain comments, not doc comments: clap turns variant doc comments into
/// per-value help, which would make every game's `--help` list a description for each value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[allow(missing_docs)]
pub enum GraphicsPreference {
    #[default]
    Auto,
    Kitty,
    Sixel,
    Iterm2,
    Off,
}

/// The image protocol actually in use after detection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GraphicsMode {
    /// kitty graphics protocol.
    Kitty,
    /// sixel.
    Sixel,
    /// iTerm2 inline images.
    Iterm2,
    #[default]
    /// No images; games draw their text fallback.
    Off,
}

impl GraphicsMode {
    /// Lower-case protocol name (`kitty`, `sixel`, `iterm2`, `off`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
            Self::Iterm2 => "iterm2",
            Self::Off => "off",
        }
    }

    /// The matching `ratatui-image` protocol type, or `None` for [`GraphicsMode::Off`].
    pub const fn protocol_type(self) -> Option<ProtocolType> {
        match self {
            Self::Kitty => Some(ProtocolType::Kitty),
            Self::Sixel => Some(ProtocolType::Sixel),
            Self::Iterm2 => Some(ProtocolType::Iterm2),
            Self::Off => None,
        }
    }
}

impl fmt::Display for GraphicsMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Size of one terminal cell in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellPixels {
    /// Width of one cell in pixels.
    pub width: u16,
    /// Height of one cell in pixels.
    pub height: u16,
}

impl CellPixels {
    /// Creates a cell size.
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
}

/// The single protocol a query reported, used to build a [`QueryResult`] in tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryProtocol {
    /// kitty graphics protocol.
    Kitty,
    /// iTerm2 inline images.
    Iterm2,
    /// sixel.
    Sixel,
    /// No image protocol (half-block characters only).
    Halfblocks,
}

/// Capability information supplied to the decision logic.
///
/// In [`detect_stdio`], this may come from ratatui-image's fallback picker when the terminal did
/// not answer or did not report capabilities or a font size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryResult {
    /// The terminal supports kitty images.
    pub kitty: bool,
    /// The terminal supports iTerm2 images.
    pub iterm2: bool,
    /// The terminal supports sixel.
    pub sixel: bool,
    /// Cell size reported by the terminal, if any.
    pub cell_pixels: Option<CellPixels>,
}

impl QueryResult {
    /// A result that supports exactly `protocol`.
    pub const fn new(protocol: QueryProtocol, cell_pixels: Option<CellPixels>) -> Self {
        Self {
            kitty: matches!(protocol, QueryProtocol::Kitty),
            iterm2: matches!(protocol, QueryProtocol::Iterm2),
            sixel: matches!(protocol, QueryProtocol::Sixel),
            cell_pixels,
        }
    }

    const fn preferred_mode(&self) -> GraphicsMode {
        if self.kitty {
            GraphicsMode::Kitty
        } else if self.iterm2 {
            GraphicsMode::Iterm2
        } else if self.sixel {
            GraphicsMode::Sixel
        } else {
            GraphicsMode::Off
        }
    }
}

/// Why detection chose its mode. Carries no text; each game words it in its own languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsReason {
    /// The preference is `off`.
    Disabled,
    /// Standard input or output is not a terminal.
    NotTerminal,
    /// `auto` inside tmux or GNU screen.
    MultiplexerAuto,
    /// `auto` found this protocol.
    Detected(GraphicsMode),
    /// The protocol was requested explicitly and the query gave the cell size.
    Explicit(GraphicsMode),
    /// The protocol was requested explicitly; the cell size came from the window size.
    ExplicitWithWindowSize,
    /// The picker reported no image protocol.
    ///
    /// This also covers ratatui-image's fallback picker after no response, no capabilities or no
    /// font size, unless the environment indicates iTerm2 and a font size is available.
    NoImageProtocol,
    /// No query result was available.
    ///
    /// With [`detect_stdio`], the capability query failed with an error other than the no-response,
    /// no-capabilities and no-font-size cases handled by ratatui-image's fallback picker.
    QueryUnavailable,
    /// This protocol was chosen but the cell size is unknown.
    MissingCellSize(GraphicsMode),
}

/// The outcome of detection: mode, cell size and the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsDetection {
    /// The protocol in use.
    pub mode: GraphicsMode,
    /// Cell size in pixels; `None` when images are off.
    pub cell_pixels: Option<CellPixels>,
    /// Why this mode was chosen.
    pub reason: GraphicsReason,
}

impl Default for GraphicsDetection {
    fn default() -> Self {
        Self {
            mode: GraphicsMode::Off,
            cell_pixels: None,
            reason: GraphicsReason::QueryUnavailable,
        }
    }
}

impl GraphicsDetection {
    /// A `ratatui-image` picker for the detected mode and cell size, or `None` when images are off.
    #[allow(deprecated)]
    pub fn picker(&self) -> Option<Picker> {
        let cell_pixels = self.cell_pixels?;
        let protocol = self.mode.protocol_type()?;
        let mut picker = Picker::from_fontsize(FontSize::new(cell_pixels.width, cell_pixels.height));
        picker.set_protocol_type(protocol);
        if self.mode == GraphicsMode::Sixel {
            picker.set_background_color(Some(Rgba([0, 0, 0, 255])));
        }
        Some(picker)
    }
}

/// Everything [`decide_graphics`] looks at. Tests fill it by hand; [`detect_stdio`] fills it from the terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectionInput {
    /// The configured preference.
    pub configured: GraphicsPreference,
    /// A preference that overrides `configured` (e.g. from the command line).
    pub override_mode: Option<GraphicsPreference>,
    /// Standard input and output are both terminals.
    pub is_terminal: bool,
    /// Running inside tmux (`TMUX` is set).
    pub in_tmux: bool,
    /// Running inside GNU screen (`STY` is set).
    pub in_screen: bool,
    /// The query result; `None` when it was not run or failed without a fallback picker.
    ///
    /// [`detect_stdio`] receives a fallback result rather than `None` when the terminal does not
    /// answer or does not report capabilities or a font size.
    pub query: Option<QueryResult>,
    /// Cell size computed from the window size.
    pub fallback_cell_pixels: Option<CellPixels>,
}

/// Decides the image mode from the preference, the environment and the query result. Pure; never touches the terminal.
pub fn decide_graphics(input: DetectionInput) -> GraphicsDetection {
    let preference = input.override_mode.unwrap_or(input.configured);
    if preference == GraphicsPreference::Off {
        return off(GraphicsReason::Disabled);
    }
    if !input.is_terminal {
        return off(GraphicsReason::NotTerminal);
    }
    if preference == GraphicsPreference::Auto && (input.in_tmux || input.in_screen) {
        return off(GraphicsReason::MultiplexerAuto);
    }
    if preference == GraphicsPreference::Auto {
        let Some(query) = input.query else {
            return off(GraphicsReason::QueryUnavailable);
        };
        let mode = query.preferred_mode();
        if mode == GraphicsMode::Off {
            return off(GraphicsReason::NoImageProtocol);
        }
        let Some(cell_pixels) = query.cell_pixels.or(input.fallback_cell_pixels) else {
            return off(GraphicsReason::MissingCellSize(mode));
        };
        return GraphicsDetection {
            mode,
            cell_pixels: Some(cell_pixels),
            reason: GraphicsReason::Detected(mode),
        };
    }

    let mode = match preference {
        GraphicsPreference::Kitty => GraphicsMode::Kitty,
        GraphicsPreference::Sixel => GraphicsMode::Sixel,
        GraphicsPreference::Iterm2 => GraphicsMode::Iterm2,
        GraphicsPreference::Auto | GraphicsPreference::Off => unreachable!(),
    };
    let queried_cell_pixels = input.query.and_then(|query| query.cell_pixels);
    let (cell_pixels, reason) = if let Some(cell_pixels) = queried_cell_pixels {
        (cell_pixels, GraphicsReason::Explicit(mode))
    } else if let Some(cell_pixels) = input.fallback_cell_pixels {
        (cell_pixels, GraphicsReason::ExplicitWithWindowSize)
    } else {
        return off(GraphicsReason::MissingCellSize(mode));
    };
    GraphicsDetection {
        mode,
        cell_pixels: Some(cell_pixels),
        reason,
    }
}

const fn off(reason: GraphicsReason) -> GraphicsDetection {
    GraphicsDetection {
        mode: GraphicsMode::Off,
        cell_pixels: None,
        reason,
    }
}

/// Terminal size in cells and in pixels (as reported by `window_size`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalPixelSize {
    /// Width in cells.
    pub columns: u16,
    /// Height in cells.
    pub rows: u16,
    /// Width in pixels.
    pub width: u16,
    /// Height in pixels.
    pub height: u16,
}

/// Recomputes the cell size after a resize. Keeps `previous` when the new size is unusable (zero).
pub fn update_cell_pixels(previous: Option<CellPixels>, size: TerminalPixelSize) -> Option<CellPixels> {
    if size.columns == 0 || size.rows == 0 || size.width == 0 || size.height == 0 {
        return previous;
    }
    let next = CellPixels::new(size.width / size.columns, size.height / size.rows);
    if next.width == 0 || next.height == 0 { previous } else { Some(next) }
}

/// Facts about the terminal the program runs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalEnvironment {
    /// Standard input and output are both terminals.
    pub is_terminal: bool,
    /// `TMUX` is set.
    pub in_tmux: bool,
    /// `STY` is set.
    pub in_screen: bool,
    /// Running over SSH (`SSH_CONNECTION`, `SSH_CLIENT` or `SSH_TTY`).
    pub ssh: bool,
    /// `TERM`.
    pub term: Option<String>,
    /// `TERM_PROGRAM`.
    pub term_program: Option<String>,
}

impl TerminalEnvironment {
    /// Reads the current process's standard streams and environment variables.
    pub fn current() -> Self {
        Self {
            is_terminal: io::stdin().is_terminal() && io::stdout().is_terminal(),
            in_tmux: nonempty_env("TMUX"),
            in_screen: nonempty_env("STY"),
            ssh: nonempty_env("SSH_CONNECTION") || nonempty_env("SSH_CLIENT") || nonempty_env("SSH_TTY"),
            term: std::env::var("TERM").ok(),
            term_program: std::env::var("TERM_PROGRAM").ok(),
        }
    }
}

fn nonempty_env(name: &str) -> bool {
    std::env::var(name).is_ok_and(|value| !value.is_empty())
}

/// Detection result together with the environment and a ready picker.
pub struct RuntimeDetection {
    /// The decision.
    pub result: GraphicsDetection,
    /// The environment it was made in.
    pub environment: TerminalEnvironment,
    /// A picker for the chosen protocol; `None` when images are off.
    pub picker: Option<Picker>,
}

/// Detects the image mode on the real terminal. Queries only when stdin/stdout are terminals and the preference allows it.
/// Call it after raw mode is enabled and before the event loop starts reading input.
pub fn detect_stdio(configured: GraphicsPreference, override_mode: Option<GraphicsPreference>) -> RuntimeDetection {
    let environment = TerminalEnvironment::current();
    let effective = override_mode.unwrap_or(configured);
    let should_query = environment.is_terminal
        && effective != GraphicsPreference::Off
        && !(effective == GraphicsPreference::Auto && (environment.in_tmux || environment.in_screen));

    let mut picker = should_query
        .then(|| {
            Picker::from_query_stdio_with_options(QueryStdioOptions {
                timeout_ms: i32::try_from(QUERY_TIMEOUT.as_millis()).unwrap_or(i32::MAX),
                ..QueryStdioOptions::default()
            })
        })
        .and_then(Result::ok);
    let query = picker.as_ref().map(query_result_from_picker);
    let fallback_cell_pixels = terminal_cell_pixels();
    let result = decide_graphics(DetectionInput {
        configured,
        override_mode,
        is_terminal: environment.is_terminal,
        in_tmux: environment.in_tmux,
        in_screen: environment.in_screen,
        query,
        fallback_cell_pixels,
    });

    if let Some(protocol_type) = result.mode.protocol_type() {
        if let Some(current) = picker.as_mut() {
            current.set_protocol_type(protocol_type);
        } else if let Some(cell) = result.cell_pixels {
            #[allow(deprecated)]
            let mut replacement = Picker::from_fontsize(FontSize::new(cell.width, cell.height));
            replacement.set_protocol_type(protocol_type);
            picker = Some(replacement);
        }
    } else {
        picker = None;
    }
    RuntimeDetection { result, environment, picker }
}

fn query_result_from_picker(picker: &Picker) -> QueryResult {
    let mut result = QueryResult {
        kitty: picker.capabilities().contains(&Capability::Kitty),
        iterm2: false,
        sixel: picker.capabilities().contains(&Capability::Sixel),
        cell_pixels: picker.capabilities().iter().find_map(|capability| match capability {
            Capability::CellSize(Some((width, height))) => Some(CellPixels::new(*width, *height)),
            _ => None,
        }),
    };
    match picker.protocol_type() {
        ProtocolType::Kitty => result.kitty = true,
        ProtocolType::Iterm2 => result.iterm2 = true,
        ProtocolType::Sixel => result.sixel = true,
        ProtocolType::Halfblocks => {}
    }
    result
}

/// Cell size computed from the terminal's reported window size, if available.
pub fn terminal_cell_pixels() -> Option<CellPixels> {
    let size = ratatui::crossterm::terminal::window_size().ok()?;
    update_cell_pixels(
        None,
        TerminalPixelSize {
            columns: size.columns,
            rows: size.rows,
            width: size.width,
            height: size.height,
        },
    )
}

/// A test image of `columns` x `rows` cells: gradient, white cell grid and coloured corner pixels.
pub fn make_demo_image(cell: CellPixels, columns: u16, rows: u16) -> DynamicImage {
    let width = u32::from(cell.width) * u32::from(columns);
    let height = u32::from(cell.height) * u32::from(rows);
    let mut image = RgbaImage::new(width, height);
    let x_denominator = width.saturating_sub(1).max(1);
    let y_denominator = height.saturating_sub(1).max(1);
    for y in 0..height {
        for x in 0..width {
            let red = (x * 220 / x_denominator) as u8;
            let green = (y * 220 / y_denominator) as u8;
            let blue = 224_u8.saturating_sub(((x + y) % 128) as u8);
            image.put_pixel(x, y, Rgba([red, green, blue, 255]));
        }
    }
    for x in 0..width {
        if x % u32::from(cell.width.max(1)) == 0 {
            for y in 0..height {
                image.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
    }
    for y in 0..height {
        if y % u32::from(cell.height.max(1)) == 0 {
            for x in 0..width {
                image.put_pixel(x, y, Rgba([255, 255, 255, 255]));
            }
        }
    }
    if width > 0 && height > 0 {
        for (x, y, color) in [
            (0, 0, [255, 64, 64, 255]),
            (width - 1, 0, [64, 255, 64, 255]),
            (0, height - 1, [64, 128, 255, 255]),
            (width - 1, height - 1, [255, 224, 64, 255]),
        ] {
            image.put_pixel(x, y, Rgba(color));
        }
    }
    DynamicImage::ImageRgba8(image)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const CELL: CellPixels = CellPixels::new(8, 16);

    fn input(preference: GraphicsPreference, is_terminal: bool, in_tmux: bool, query_protocol: QueryProtocol) -> DetectionInput {
        DetectionInput {
            configured: preference,
            override_mode: None,
            is_terminal,
            in_tmux,
            in_screen: false,
            query: Some(QueryResult::new(query_protocol, Some(CELL))),
            fallback_cell_pixels: None,
        }
    }

    #[test]
    fn terminal_query_timeout_is_two_seconds() {
        assert_eq!(QUERY_TIMEOUT, Duration::from_secs(2));
    }

    #[test]
    fn detection_rule_table_covers_preferences_terminal_tmux_and_query_results() {
        let preferences = [
            GraphicsPreference::Auto,
            GraphicsPreference::Kitty,
            GraphicsPreference::Sixel,
            GraphicsPreference::Iterm2,
            GraphicsPreference::Off,
        ];
        let query_protocols = [
            QueryProtocol::Kitty,
            QueryProtocol::Iterm2,
            QueryProtocol::Sixel,
            QueryProtocol::Halfblocks,
        ];

        for configured in preferences {
            for is_terminal in [false, true] {
                for in_tmux in [false, true] {
                    for query_protocol in query_protocols {
                        let result = decide_graphics(input(configured, is_terminal, in_tmux, query_protocol));
                        let expected = if configured == GraphicsPreference::Off || !is_terminal || configured == GraphicsPreference::Auto && in_tmux {
                            GraphicsMode::Off
                        } else {
                            match configured {
                                GraphicsPreference::Auto => match query_protocol {
                                    QueryProtocol::Kitty => GraphicsMode::Kitty,
                                    QueryProtocol::Iterm2 => GraphicsMode::Iterm2,
                                    QueryProtocol::Sixel => GraphicsMode::Sixel,
                                    QueryProtocol::Halfblocks => GraphicsMode::Off,
                                },
                                GraphicsPreference::Kitty => GraphicsMode::Kitty,
                                GraphicsPreference::Sixel => GraphicsMode::Sixel,
                                GraphicsPreference::Iterm2 => GraphicsMode::Iterm2,
                                GraphicsPreference::Off => GraphicsMode::Off,
                            }
                        };
                        assert_eq!(
                            result.mode, expected,
                            "configured={configured:?} terminal={is_terminal} tmux={in_tmux} query={query_protocol:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn query_absence_halfblocks_and_screen_have_distinct_off_reasons() {
        let mut absent = input(GraphicsPreference::Auto, true, false, QueryProtocol::Kitty);
        absent.query = None;
        assert_eq!(decide_graphics(absent).reason, GraphicsReason::QueryUnavailable);

        let halfblocks = input(GraphicsPreference::Auto, true, false, QueryProtocol::Halfblocks);
        assert_eq!(decide_graphics(halfblocks).reason, GraphicsReason::NoImageProtocol);

        let mut screen = input(GraphicsPreference::Auto, true, false, QueryProtocol::Kitty);
        screen.in_screen = true;
        assert_eq!(decide_graphics(screen).reason, GraphicsReason::MultiplexerAuto);
    }

    #[test]
    fn auto_prefers_kitty_then_iterm2_then_sixel() {
        let mut value = input(GraphicsPreference::Auto, true, false, QueryProtocol::Sixel);
        value.query = Some(QueryResult {
            kitty: true,
            iterm2: true,
            sixel: true,
            cell_pixels: Some(CELL),
        });
        assert_eq!(decide_graphics(value.clone()).mode, GraphicsMode::Kitty);
        value.query.as_mut().unwrap().kitty = false;
        assert_eq!(decide_graphics(value).mode, GraphicsMode::Iterm2);
    }

    #[test]
    fn explicit_mode_uses_fallback_or_reports_missing_cell_size() {
        let mut fallback = input(GraphicsPreference::Kitty, true, false, QueryProtocol::Halfblocks);
        fallback.query.as_mut().unwrap().cell_pixels = None;
        fallback.fallback_cell_pixels = Some(CELL);
        let result = decide_graphics(fallback);
        assert_eq!(result.mode, GraphicsMode::Kitty);
        assert_eq!(result.cell_pixels, Some(CELL));
        assert_eq!(result.reason, GraphicsReason::ExplicitWithWindowSize);

        let mut missing = input(GraphicsPreference::Sixel, true, false, QueryProtocol::Halfblocks);
        missing.query.as_mut().unwrap().cell_pixels = None;
        let result = decide_graphics(missing);
        assert_eq!(result.mode, GraphicsMode::Off);
        assert_eq!(result.reason, GraphicsReason::MissingCellSize(GraphicsMode::Sixel));
    }

    #[test]
    fn non_terminal_wins_over_explicit_mode_and_override_wins_over_configured() {
        let result = decide_graphics(input(GraphicsPreference::Kitty, false, false, QueryProtocol::Kitty));
        assert_eq!(result.reason, GraphicsReason::NotTerminal);

        let mut overridden = input(GraphicsPreference::Off, true, false, QueryProtocol::Kitty);
        overridden.override_mode = Some(GraphicsPreference::Iterm2);
        assert_eq!(decide_graphics(overridden).mode, GraphicsMode::Iterm2);
    }

    #[test]
    fn resize_recomputes_valid_cell_pixels_and_keeps_previous_on_zero() {
        assert_eq!(
            update_cell_pixels(
                Some(CELL),
                TerminalPixelSize {
                    columns: 120,
                    rows: 40,
                    width: 960,
                    height: 720,
                },
            ),
            Some(CellPixels::new(8, 18))
        );
        for size in [
            TerminalPixelSize {
                columns: 0,
                rows: 40,
                width: 960,
                height: 720,
            },
            TerminalPixelSize {
                columns: 120,
                rows: 40,
                width: 0,
                height: 720,
            },
            TerminalPixelSize {
                columns: 120,
                rows: 40,
                width: 1,
                height: 1,
            },
        ] {
            assert_eq!(update_cell_pixels(Some(CELL), size), Some(CELL));
        }
    }

    #[test]
    fn demo_image_has_exact_cell_dimensions_grid_gradient_and_corner_marks() {
        let rgba = make_demo_image(CellPixels::new(4, 3), 5, 4).to_rgba8();
        assert_eq!(rgba.dimensions(), (20, 12));
        assert_eq!(rgba.get_pixel(0, 0).0, [255, 64, 64, 255]);
        assert_eq!(rgba.get_pixel(19, 0).0, [64, 255, 64, 255]);
        assert_eq!(rgba.get_pixel(0, 11).0, [64, 128, 255, 255]);
        assert_eq!(rgba.get_pixel(19, 11).0, [255, 224, 64, 255]);
        assert_eq!(rgba.get_pixel(4, 5).0, [255, 255, 255, 255]);
        assert_eq!(rgba.get_pixel(6, 3).0, [255, 255, 255, 255]);
        assert_ne!(rgba.get_pixel(6, 5), rgba.get_pixel(14, 8));
    }

    #[cfg(feature = "clap")]
    #[test]
    fn preference_parses_as_a_clap_value_enum() {
        use clap::ValueEnum;
        assert_eq!(GraphicsPreference::from_str("iterm2", false), Ok(GraphicsPreference::Iterm2));
        assert_eq!(GraphicsPreference::value_variants().len(), 5);
    }

    #[cfg(feature = "clap")]
    #[test]
    fn preference_values_carry_no_help_text() {
        use clap::ValueEnum;
        for value in GraphicsPreference::value_variants() {
            let possible = value.to_possible_value().expect("every variant is a possible value");
            assert!(possible.get_help().is_none(), "{} has help text", possible.get_name());
        }
    }
}
