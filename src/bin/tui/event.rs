//! Input + tick event source for the TUI main loop.
//! Scans run on a separate thread/channel so the UI never blocks
//! (replaces the ad-hoc `cancel_event` polling from scanner.py).

use std::time::Duration;

pub enum AppEvent {
    Key(crossterm::event::KeyEvent),
    Tick,
    // TODO: ScanProgress(ScanUpdate), ScanFinished(Vec<Device>)
}

pub fn next_event(tick_rate: Duration) -> std::io::Result<AppEvent> {
    if crossterm::event::poll(tick_rate)? {
        if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
            return Ok(AppEvent::Key(key));
        }
    }
    Ok(AppEvent::Tick)
}
