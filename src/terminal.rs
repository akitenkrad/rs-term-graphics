//! Terminal setup and teardown that is safe with kitty images and panics.
//!
//! Teardown always runs in this order:
//!
//! 1. delete kitty images while still on the alternate screen (only in kitty mode),
//! 2. leave the alternate screen and show the cursor,
//! 3. disable raw mode.
//!
//! The panic hook installed by [`install_panic_hook`] runs the same steps before the panic message
//! is printed, and [`TerminalGuard`] does not repeat them afterwards.
//!
//! The shortest use is [`run`]:
//!
//! ```no_run
//! use term_graphics::graphics::GraphicsPreference;
//!
//! fn main() -> std::io::Result<()> {
//!     term_graphics::terminal::run(GraphicsPreference::Auto, None, |terminal, detected| {
//!         // event loop: terminal.draw(...), crossterm::event::read(), ...
//!         let _ = (terminal, detected.result.mode);
//!         Ok(())
//!     })
//! }
//! ```

use std::io::{self, Write as _};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::{Hide, Show};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode};

use crate::graphics::{self, GraphicsMode, GraphicsPreference, RuntimeDetection};

/// The escape sequence that deletes every kitty image (`a=d,d=A`).
pub const KITTY_DELETE_ALL: &[u8] = b"\x1b_Ga=d,d=A\x1b\\";

/// The individual steps of restoring the terminal. [`CrosstermCleanup`] is the real one;
/// tests implement it to record the order of the steps.
pub trait CleanupActions {
    /// Deletes all kitty images on the current (alternate) screen.
    fn delete_kitty_images(&mut self) -> io::Result<()>;
    /// Leaves the alternate screen and shows the cursor.
    fn leave_screen_and_show_cursor(&mut self) -> io::Result<()>;
    /// Disables raw mode.
    fn disable_raw_mode(&mut self) -> io::Result<()>;

    /// True when someone else (the panic hook) has already restored the terminal.
    fn restored_elsewhere(&self) -> bool {
        false
    }

    /// Called once the guard has restored the terminal itself.
    fn mark_restored(&mut self) {}

    /// Tells the panic hook whether kitty images must be deleted.
    fn set_kitty_active(&mut self, _active: bool) {}
}

/// Set while the alternate screen is active and the panic hook still has to restore it.
static TERMINAL_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Set while kitty images may be on the alternate screen.
static KITTY_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Restores the terminal before the panic message is printed, in the same order as
/// [`TerminalGuard::restore`] (delete kitty images on the alternate screen, leave it, leave raw mode).
/// Without this, the default hook prints the message on the alternate screen and it is lost.
///
/// Only panics on the thread named `main` restore the terminal; a panic in a worker thread does not
/// end the TUI. Installing more than once is a no-op.
pub fn install_panic_hook() {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // A panic in a worker thread (e.g. a background solver) does not end the TUI.
            let on_main_thread = std::thread::current().name() == Some("main");
            if on_main_thread && TERMINAL_ACTIVE.swap(false, Ordering::SeqCst) {
                let mut cleanup = CrosstermCleanup;
                if KITTY_ACTIVE.load(Ordering::SeqCst) {
                    let _ = cleanup.delete_kitty_images();
                }
                let _ = cleanup.leave_screen_and_show_cursor();
                let _ = CleanupActions::disable_raw_mode(&mut cleanup);
            }
            previous(info);
        }));
    });
}

/// The real cleanup on standard output through crossterm. Shares its state with the panic hook.
#[derive(Debug, Default)]
pub struct CrosstermCleanup;

impl CleanupActions for CrosstermCleanup {
    fn restored_elsewhere(&self) -> bool {
        !TERMINAL_ACTIVE.load(Ordering::SeqCst)
    }

    fn mark_restored(&mut self) {
        TERMINAL_ACTIVE.store(false, Ordering::SeqCst);
    }

    fn set_kitty_active(&mut self, active: bool) {
        KITTY_ACTIVE.store(active, Ordering::SeqCst);
    }

    fn delete_kitty_images(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout();
        stdout.write_all(KITTY_DELETE_ALL)?;
        stdout.flush()
    }

    fn leave_screen_and_show_cursor(&mut self) -> io::Result<()> {
        execute!(io::stdout(), LeaveAlternateScreen, Show)
    }

    fn disable_raw_mode(&mut self) -> io::Result<()> {
        disable_raw_mode()
    }
}

/// Restores the terminal when dropped (or when [`TerminalGuard::restore`] is called), at most once.
pub struct TerminalGuard<C: CleanupActions> {
    cleanup: C,
    raw_active: bool,
    screen_active: bool,
    graphics_mode: GraphicsMode,
    restored: bool,
}

impl<C: CleanupActions> TerminalGuard<C> {
    /// A guard that has not entered the alternate screen yet. `raw_active` says whether raw mode is on.
    pub fn new(cleanup: C, raw_active: bool) -> Self {
        Self {
            cleanup,
            raw_active,
            screen_active: false,
            graphics_mode: GraphicsMode::Off,
            restored: false,
        }
    }

    #[cfg(test)]
    fn for_test(cleanup: C, graphics_mode: GraphicsMode) -> Self {
        Self {
            cleanup,
            raw_active: true,
            screen_active: true,
            graphics_mode,
            restored: false,
        }
    }

    /// Records that the alternate screen is now active, so restoring will leave it.
    pub fn set_screen_active(&mut self) {
        self.screen_active = true;
    }

    /// Records the image mode in use. In kitty mode the images are deleted before leaving the screen.
    pub fn set_graphics_mode(&mut self, graphics_mode: GraphicsMode) {
        self.graphics_mode = graphics_mode;
        self.cleanup.set_kitty_active(graphics_mode == GraphicsMode::Kitty);
    }

    /// The image mode recorded by [`TerminalGuard::set_graphics_mode`].
    pub fn graphics_mode(&self) -> GraphicsMode {
        self.graphics_mode
    }

    /// Restores the terminal. Later calls (and the drop) do nothing. Every step runs even if an
    /// earlier one fails; the first error is returned.
    pub fn restore(&mut self) -> io::Result<()> {
        if self.restored {
            return Ok(());
        }
        self.restored = true;
        if self.screen_active && self.cleanup.restored_elsewhere() {
            // The panic hook already ran the same steps; only raw mode may remain.
            return if self.raw_active { self.cleanup.disable_raw_mode() } else { Ok(()) };
        }
        let mut first_error = None;
        if self.screen_active
            && self.graphics_mode == GraphicsMode::Kitty
            && let Err(error) = self.cleanup.delete_kitty_images()
        {
            first_error = Some(error);
        }
        if self.screen_active {
            remember_cleanup_error(&mut first_error, self.cleanup.leave_screen_and_show_cursor());
        }
        if self.raw_active {
            remember_cleanup_error(&mut first_error, self.cleanup.disable_raw_mode());
        }
        self.cleanup.mark_restored();
        first_error.map_or(Ok(()), Err)
    }
}

impl<C: CleanupActions> Drop for TerminalGuard<C> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

/// Keeps the first error of a sequence of cleanup steps.
pub fn remember_cleanup_error(first_error: &mut Option<io::Error>, result: io::Result<()>) {
    if first_error.is_none()
        && let Err(error) = result
    {
        *first_error = Some(error);
    }
}

/// Installs the panic hook, enables raw mode, enters the alternate screen and hides the cursor.
///
/// The returned guard restores the terminal when dropped. Run [`graphics::detect_stdio`] after this
/// (raw mode is needed for the query) and pass its mode to [`TerminalGuard::set_graphics_mode`].
pub fn init_terminal() -> io::Result<(ratatui::DefaultTerminal, TerminalGuard<CrosstermCleanup>)> {
    install_panic_hook();
    enable_raw_mode()?;
    let mut terminal_guard = TerminalGuard::new(CrosstermCleanup, true);
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, Hide)?;
    terminal_guard.set_screen_active();
    TERMINAL_ACTIVE.store(true, Ordering::SeqCst);
    let terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    Ok((terminal, terminal_guard))
}

/// Initialises the terminal, detects the image mode, runs `body`, and restores the terminal.
///
/// `body` receives the terminal and the detection (move `detected.result` into the app, or return it
/// to print a report after the screen is restored). The terminal is restored even when `body` fails
/// or panics; an error from `body` takes precedence over a restore error.
pub fn run<R>(
    preference: GraphicsPreference,
    override_mode: Option<GraphicsPreference>,
    body: impl FnOnce(&mut ratatui::DefaultTerminal, RuntimeDetection) -> io::Result<R>,
) -> io::Result<R> {
    let (mut terminal, mut terminal_guard) = init_terminal()?;
    // The query runs after raw mode starts and before the event loop reads input.
    let detected = graphics::detect_stdio(preference, override_mode);
    terminal_guard.set_graphics_mode(detected.result.mode);
    let result = body(&mut terminal, detected);
    let restored = terminal_guard.restore();
    let value = result?;
    restored?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct RecordingCleanup(std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>);

    struct RestoredByHook(RecordingCleanup);

    impl CleanupActions for RestoredByHook {
        fn delete_kitty_images(&mut self) -> io::Result<()> {
            self.0.delete_kitty_images()
        }

        fn leave_screen_and_show_cursor(&mut self) -> io::Result<()> {
            self.0.leave_screen_and_show_cursor()
        }

        fn disable_raw_mode(&mut self) -> io::Result<()> {
            self.0.disable_raw_mode()
        }

        fn restored_elsewhere(&self) -> bool {
            true
        }
    }

    #[test]
    fn terminal_guard_does_not_delete_kitty_images_again_after_panic_hook() {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut guard = TerminalGuard::for_test(RestoredByHook(RecordingCleanup(events.clone())), GraphicsMode::Kitty);
        guard.restore().unwrap();
        guard.restore().unwrap();
        assert_eq!(*events.borrow(), ["raw-off"]);
    }

    impl CleanupActions for RecordingCleanup {
        fn delete_kitty_images(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("delete");
            Ok(())
        }

        fn leave_screen_and_show_cursor(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("leave");
            Ok(())
        }

        fn disable_raw_mode(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("raw-off");
            Ok(())
        }
    }

    #[test]
    fn terminal_guard_deletes_kitty_images_before_restoring_and_only_once() {
        for (mode, expected) in [
            (GraphicsMode::Kitty, vec!["delete", "leave", "raw-off"]),
            (GraphicsMode::Sixel, vec!["leave", "raw-off"]),
            (GraphicsMode::Iterm2, vec!["leave", "raw-off"]),
            (GraphicsMode::Off, vec!["leave", "raw-off"]),
        ] {
            let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let mut guard = TerminalGuard::for_test(RecordingCleanup(events.clone()), mode);
            guard.restore().unwrap();
            guard.restore().unwrap();
            assert_eq!(*events.borrow(), expected, "{mode:?}");
        }
    }

    #[test]
    fn terminal_guard_restores_during_panic_unwind() {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let cleanup = RecordingCleanup(events.clone());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = TerminalGuard::for_test(cleanup, GraphicsMode::Kitty);
            panic!("test panic");
        }));
        assert!(result.is_err());
        assert_eq!(*events.borrow(), ["delete", "leave", "raw-off"]);
    }

    #[test]
    fn guard_before_the_alternate_screen_only_leaves_raw_mode() {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut guard = TerminalGuard::new(RecordingCleanup(events.clone()), true);
        guard.set_graphics_mode(GraphicsMode::Kitty);
        guard.restore().unwrap();
        assert_eq!(*events.borrow(), ["raw-off"]);
    }

    #[test]
    fn first_cleanup_error_is_kept() {
        let mut first = None;
        remember_cleanup_error(&mut first, Ok(()));
        remember_cleanup_error(&mut first, Err(io::Error::other("a")));
        remember_cleanup_error(&mut first, Err(io::Error::other("b")));
        assert_eq!(first.unwrap().to_string(), "a");
    }
}
