//! A mirror of the wrapped program's screen.
//!
//! DrunkCodex passes every byte of child output through unchanged. In PTY mode
//! with prompts enabled it also feeds those bytes into a `vt100` parser, which
//! gives it three things:
//!
//! - Safe moments to write. Prompt bytes are only written between complete
//!   escape sequences and UTF-8 characters, never inside one.
//! - The window title. Codex puts a braille spinner at the start of the title
//!   while it works (`⠋ Fix the tests | project`), which is a far better
//!   "agent is working" signal than output silence: its status line redraws
//!   several times a second while it works and goes silent while it waits.
//! - Knowledge of what is on screen, so that a prompt box drawn over a
//!   full-screen program can later be erased by redrawing exactly what was
//!   underneath it.
//!
//! On the alternate screen (full-screen programs such as Codex's default UI)
//! prompts appear as a box in the top-right corner, drawn with absolute cursor
//! moves and no line breaks, so nothing scrolls. On the main screen the mirror
//! cannot know what was on screen before the child started, so prompts keep
//! the printed popup (`render_prompt_line`), which scrolls with the output.

use std::num::NonZeroU16;
use std::time::{Duration, Instant};

use crate::prompt::{PromptBox, PromptColor, render_prompt_line};

/// How long the corner prompt box stays on a full-screen program.
pub const OVERLAY_VISIBLE_FOR: Duration = Duration::from_secs(10);

const MIN_OVERLAY_ROWS: u16 = 6;
const MIN_OVERLAY_COLS: u16 = 20;
const MAX_TITLE_BYTES: usize = 1024;
const MAX_CSI_BYTES: usize = 32;

/// True when a window title says the agent is working: it starts with a
/// braille spinner frame (U+2800..=U+28FF), as Codex's titles do.
pub fn is_working_title(title: &str) -> bool {
    title
        .trim_start()
        .chars()
        .next()
        .is_some_and(|first| ('\u{2800}'..='\u{28ff}').contains(&first))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EscapeState {
    Ground,
    Escape,
    EscapeIntermediate,
    Csi,
    String,
    StringEscape,
}

/// Tracks where a byte stream stands between escape sequences.
///
/// This is not a terminal emulator. It answers two questions about the bytes
/// it has seen: is the stream at a boundary where other bytes can be inserted
/// safely, and could the last chunk have moved existing lines (scrolled,
/// inserted or deleted lines or characters, or switched screens)?
#[derive(Debug, Clone)]
pub struct StreamState {
    state: EscapeState,
    utf8_remaining: u8,
    csi: Vec<u8>,
}

impl Default for StreamState {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamState {
    pub fn new() -> Self {
        Self {
            state: EscapeState::Ground,
            utf8_remaining: 0,
            csi: Vec::with_capacity(MAX_CSI_BYTES),
        }
    }

    /// True when the stream is not inside an escape sequence or a UTF-8 character.
    pub fn at_boundary(&self) -> bool {
        self.state == EscapeState::Ground && self.utf8_remaining == 0
    }

    /// Advances over `bytes` and returns true if they may have moved lines
    /// already on screen.
    pub fn scan(&mut self, bytes: &[u8]) -> bool {
        let mut may_move = false;
        for &byte in bytes {
            may_move |= self.step(byte);
        }
        may_move
    }

    fn step(&mut self, byte: u8) -> bool {
        match self.state {
            EscapeState::Ground => self.ground(byte),
            EscapeState::Escape => self.escape(byte),
            EscapeState::EscapeIntermediate => match byte {
                0x1b => {
                    self.state = EscapeState::Escape;
                    false
                }
                0x30..=0x7e | 0x18 | 0x1a => {
                    self.state = EscapeState::Ground;
                    false
                }
                _ => moves_lines_as_control(byte),
            },
            EscapeState::Csi => match byte {
                0x40..=0x7e => {
                    self.state = EscapeState::Ground;
                    let moves = csi_moves_lines(&self.csi, byte);
                    self.csi.clear();
                    moves
                }
                0x1b => {
                    self.state = EscapeState::Escape;
                    self.csi.clear();
                    false
                }
                0x18 | 0x1a => {
                    self.state = EscapeState::Ground;
                    self.csi.clear();
                    false
                }
                0x20..=0x3f => {
                    if self.csi.len() < MAX_CSI_BYTES {
                        self.csi.push(byte);
                    }
                    false
                }
                _ => moves_lines_as_control(byte),
            },
            EscapeState::String => match byte {
                0x07 | 0x18 | 0x1a => {
                    self.state = EscapeState::Ground;
                    false
                }
                0x1b => {
                    self.state = EscapeState::StringEscape;
                    false
                }
                _ => false,
            },
            EscapeState::StringEscape => {
                if byte == b'\\' {
                    self.state = EscapeState::Ground;
                    false
                } else {
                    self.escape(byte)
                }
            }
        }
    }

    fn ground(&mut self, byte: u8) -> bool {
        if self.utf8_remaining > 0 {
            if (0x80..=0xbf).contains(&byte) {
                self.utf8_remaining -= 1;
                return false;
            }
            self.utf8_remaining = 0;
        }

        match byte {
            0x1b => {
                self.state = EscapeState::Escape;
                false
            }
            0xc2..=0xdf => {
                self.utf8_remaining = 1;
                false
            }
            0xe0..=0xef => {
                self.utf8_remaining = 2;
                false
            }
            0xf0..=0xf4 => {
                self.utf8_remaining = 3;
                false
            }
            _ => moves_lines_as_control(byte),
        }
    }

    fn escape(&mut self, byte: u8) -> bool {
        match byte {
            b'[' => {
                self.state = EscapeState::Csi;
                self.csi.clear();
                false
            }
            b']' | b'P' | b'X' | b'^' | b'_' => {
                self.state = EscapeState::String;
                false
            }
            0x20..=0x2f => {
                self.state = EscapeState::EscapeIntermediate;
                false
            }
            0x1b => false,
            // IND, NEL, RI and RIS can scroll or clear the screen.
            b'D' | b'E' | b'M' | b'c' => {
                self.state = EscapeState::Ground;
                true
            }
            0x30..=0x7e | 0x18 | 0x1a => {
                self.state = EscapeState::Ground;
                false
            }
            _ => moves_lines_as_control(byte),
        }
    }
}

/// LF, VT and FF scroll when the cursor is on the bottom margin.
fn moves_lines_as_control(byte: u8) -> bool {
    matches!(byte, 0x0a..=0x0c)
}

fn csi_moves_lines(params: &[u8], final_byte: u8) -> bool {
    match final_byte {
        // Scroll up/down, insert/delete lines, insert/delete characters.
        b'S' | b'T' | b'L' | b'M' | b'@' | b'P' => true,
        // Switching between the main and alternate screens.
        b'h' | b'l' => match params.split_first() {
            Some((b'?', modes)) => modes
                .split(|&byte| byte == b';')
                .any(|mode| matches!(mode, b"47" | b"1047" | b"1049")),
            _ => false,
        },
        _ => false,
    }
}

#[derive(Debug, Default)]
struct TitleWatcher {
    title: Vec<u8>,
    changed: bool,
    scrolled: bool,
}

impl TitleWatcher {
    fn set_title(&mut self, title: &[u8]) {
        self.title.clear();
        self.title
            .extend_from_slice(&title[..title.len().min(MAX_TITLE_BYTES)]);
        self.changed = true;
    }
}

impl vt100::Callbacks for TitleWatcher {
    fn set_window_title(&mut self, _: &mut vt100::Screen, title: &[u8]) {
        self.set_title(title);
    }

    // vt100 splits OSC parameters on ';', so a title containing ';' arrives here.
    fn unhandled_osc(&mut self, _: &mut vt100::Screen, params: &[&[u8]]) {
        if let [kind, title @ ..] = params {
            if (*kind == b"0" || *kind == b"2") && title.len() > 1 {
                self.set_title(&title.join(&b';'));
            }
        }
    }

    // Catches scrolls the byte scan cannot see, such as text wrapping past the
    // bottom-right corner. Only fires when the scroll region starts at the top.
    fn on_scroll(&mut self, _: vt100::capture::RowContents<'_>, _: bool) {
        self.scrolled = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Region {
    top: u16,
    rows: u16,
    col: u16,
}

#[derive(Debug)]
struct Overlay {
    prompt: String,
    color: PromptColor,
    expires_at: Instant,
    drawn: Option<Region>,
}

/// Mirrors the child's screen and decides when and how prompts are drawn.
///
/// Every method appends the bytes to send to the real terminal to `out`.
pub struct ScreenMirror {
    parser: vt100::Parser<TitleWatcher>,
    stream: StreamState,
    busy: bool,
    overlay: Option<Overlay>,
    pending_print: Option<String>,
}

impl ScreenMirror {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            parser: vt100::Parser::new_with_callbacks(
                non_zero(rows),
                non_zero(cols),
                0,
                TitleWatcher::default(),
            ),
            stream: StreamState::new(),
            busy: false,
            overlay: None,
            pending_print: None,
        }
    }

    /// Whether the child's title currently says it is working.
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Whether a corner prompt box is currently drawn on screen.
    pub fn overlay_visible(&self) -> bool {
        self.overlay
            .as_ref()
            .is_some_and(|overlay| overlay.drawn.is_some())
    }

    /// Passes child output through. Returns the new working state if the
    /// child's title changed it.
    pub fn child_output(&mut self, bytes: &[u8], out: &mut Vec<u8>) -> Option<bool> {
        // A drawn box always sits at a boundary, so this is the screen as the
        // child last left it.
        let restore = self.drawn_region().map(|region| self.restore_bytes(region));

        self.parser.callbacks_mut().scrolled = false;
        let scanned_move = self.stream.scan(bytes);
        self.parser.process(bytes);
        let may_move = scanned_move || std::mem::take(&mut self.parser.callbacks_mut().scrolled);

        if let Some(restore) = restore {
            // Lines that move would carry the box with them, and bytes that
            // end inside a sequence leave no safe point to redraw it. In both
            // cases erase it first; it is redrawn at the next boundary.
            if may_move || !self.stream.at_boundary() {
                out.extend_from_slice(restore.as_bytes());
                self.mark_overlay_erased();
            }
        }

        out.extend_from_slice(bytes);

        if self.stream.at_boundary() {
            self.flush(out);
        }

        self.take_busy_change()
    }

    /// Shows a prompt: a corner box on the alternate screen, the printed
    /// popup on the main screen. Either waits for the next boundary if the
    /// child is mid-sequence.
    pub fn show_prompt(
        &mut self,
        prompt: &str,
        color: PromptColor,
        now: Instant,
        out: &mut Vec<u8>,
    ) {
        if self.parser.screen().alternate_screen() {
            self.erase_overlay(out);
            self.overlay = Some(Overlay {
                prompt: prompt.to_owned(),
                color,
                expires_at: now + OVERLAY_VISIBLE_FOR,
                drawn: None,
            });
        } else {
            self.pending_print = Some(render_prompt_line(prompt, color));
        }

        if self.stream.at_boundary() {
            self.flush(out);
        }
    }

    /// Removes the corner box once it has been shown long enough.
    pub fn tick(&mut self, now: Instant, out: &mut Vec<u8>) {
        if self
            .overlay
            .as_ref()
            .is_some_and(|overlay| now >= overlay.expires_at)
        {
            self.erase_overlay(out);
            self.overlay = None;
        }
    }

    /// Follows a terminal resize. A drawn box is forgotten rather than erased,
    /// because the terminal has already reflowed; the child redraws after a
    /// resize and the box is drawn again at its new position.
    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.parser.set_size(non_zero(rows), non_zero(cols));
        self.mark_overlay_erased();
    }

    /// Erases the box, if drawn, and drops anything not yet shown.
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        self.erase_overlay(out);
        self.overlay = None;
        self.pending_print = None;
    }

    fn take_busy_change(&mut self) -> Option<bool> {
        let watcher = self.parser.callbacks_mut();
        if !std::mem::take(&mut watcher.changed) {
            return None;
        }

        let busy = is_working_title(&String::from_utf8_lossy(&watcher.title));
        if busy == self.busy {
            return None;
        }

        self.busy = busy;
        Some(busy)
    }

    fn drawn_region(&self) -> Option<Region> {
        self.overlay.as_ref().and_then(|overlay| overlay.drawn)
    }

    fn mark_overlay_erased(&mut self) {
        if let Some(overlay) = &mut self.overlay {
            overlay.drawn = None;
        }
    }

    fn erase_overlay(&mut self, out: &mut Vec<u8>) {
        if let Some(region) = self.drawn_region() {
            out.extend_from_slice(self.restore_bytes(region).as_bytes());
            self.mark_overlay_erased();
        }
    }

    /// Writes whatever is waiting. Only called at a boundary.
    fn flush(&mut self, out: &mut Vec<u8>) {
        if let Some(print) = self.pending_print.take() {
            out.extend_from_slice(print.as_bytes());
        }

        if !self.parser.screen().alternate_screen() {
            return;
        }

        let Some(overlay) = &self.overlay else {
            return;
        };
        let (rows, cols) = self.size();
        if rows < MIN_OVERLAY_ROWS || cols < MIN_OVERLAY_COLS {
            return;
        }

        // Redraw every time: the child may have drawn over part of the box.
        let prompt_box = PromptBox::new(&overlay.prompt, Some(usize::from(cols) - 2));
        let width = u16::try_from(prompt_box.width()).unwrap_or(cols);
        let region = Region {
            top: 0,
            rows: 4,
            col: cols.saturating_sub(width + 1),
        };
        if let Some(previous) = overlay.drawn {
            if previous != region {
                out.extend_from_slice(self.restore_bytes(previous).as_bytes());
            }
        }

        let mut draw = String::from("\x1b[?25l");
        for (offset, line) in (0_u16..).zip(prompt_box.lines(overlay.color)) {
            draw.push_str(&format!(
                "\x1b[{};{}H\x1b[m{line}",
                region.top + offset + 1,
                region.col + 1
            ));
        }
        self.push_cursor_state(&mut draw);
        out.extend_from_slice(draw.as_bytes());

        if let Some(overlay) = &mut self.overlay {
            overlay.drawn = Some(region);
        }
    }

    /// Bytes that redraw `region`, from its left edge to the right edge of the
    /// screen, as the child last drew it, then put the cursor and drawing
    /// attributes back where the child left them.
    fn restore_bytes(&self, region: Region) -> String {
        let screen = self.parser.screen();
        let (_, cols) = self.size();
        let mut restore = String::new();

        for row in region.top..region.top + region.rows {
            // Covering half of a wide character erases all of it.
            let start = if region.col > 0
                && screen
                    .cell(row, region.col - 1)
                    .is_some_and(vt100::Cell::is_wide)
            {
                region.col - 1
            } else {
                region.col
            };
            let contents = screen
                .rows_formatted(start, cols - start)
                .nth(usize::from(row))
                .unwrap_or_default();
            // rows_formatted skips blank cells, so clear the span first.
            restore.push_str(&format!(
                "\x1b[{row};{col}H\x1b[m\x1b[K\x1b[{row};{col}H{contents}",
                row = row + 1,
                col = start + 1
            ));
        }

        self.push_cursor_state(&mut restore);
        restore
    }

    fn push_cursor_state(&self, bytes: &mut String) {
        let screen = self.parser.screen();
        bytes.push_str("\x1b[m");
        bytes.push_str(&screen.cursor_state_formatted());
        bytes.push_str(&screen.attributes_formatted());
    }

    fn size(&self) -> (u16, u16) {
        let (rows, cols) = self.parser.screen().size();
        (rows.get(), cols.get())
    }
}

fn non_zero(value: u16) -> NonZeroU16 {
    NonZeroU16::new(value).unwrap_or(NonZeroU16::MIN)
}
