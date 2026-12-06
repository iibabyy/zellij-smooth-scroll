use std::collections::BTreeMap;
use zellij_tile::prelude::*;

use crate::animation::{lines_for, Amount, Animator, Direction, Easing, Scroll};

const DEFAULT_DURATION_MS: u64 = 150;
const DEFAULT_FRAME_MS: u64 = 16;

pub struct State {
    animator: Animator<u32>,
    frame_secs: f64,
    timer_pending: bool,
    permissions_granted: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            animator: Animator::new(DEFAULT_DURATION_MS, Easing::Quadratic),
            frame_secs: DEFAULT_FRAME_MS as f64 / 1000.0,
            timer_pending: false,
            permissions_granted: false,
        }
    }
}

fn apply(scroll: Scroll<u32>) {
    let pane = PaneId::Terminal(scroll.pane);
    for _ in 0..scroll.lines {
        match scroll.direction {
            Direction::Up => scroll_up_in_pane_id(pane),
            Direction::Down => scroll_down_in_pane_id(pane),
        }
    }
}

impl State {
    fn schedule(&mut self) {
        if !self.timer_pending && self.animator.is_animating() {
            self.timer_pending = true;
            set_timeout(self.frame_secs);
        }
    }
}

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        let parse_ms = |key: &str, default: u64| {
            configuration
                .get(key)
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(default)
        };
        let duration_ms = parse_ms("duration_ms", DEFAULT_DURATION_MS);
        let frame_ms = parse_ms("frame_ms", DEFAULT_FRAME_MS).max(1);
        let easing = configuration
            .get("easing")
            .and_then(|v| Easing::parse(v))
            .unwrap_or(Easing::Quadratic);
        self.animator = Animator::new(duration_ms, easing);
        self.frame_secs = frame_ms as f64 / 1000.0;

        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
        ]);
        subscribe(&[EventType::Timer, EventType::PermissionRequestResult]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                self.permissions_granted = status == PermissionStatus::Granted;
                true
            },
            Event::Timer(elapsed) => {
                self.timer_pending = false;
                if let Some(scroll) = self.animator.tick(elapsed) {
                    apply(scroll);
                }
                self.schedule();
                false
            },
            _ => false,
        }
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        if pipe_message.source != PipeSource::Keybind {
            return false;
        }
        let (amount, direction) = match pipe_message.payload.as_deref().map(str::trim) {
            Some("half_up") => (Amount::HalfPage, Direction::Up),
            Some("half_down") => (Amount::HalfPage, Direction::Down),
            Some("page_up") => (Amount::Page, Direction::Up),
            Some("page_down") => (Amount::Page, Direction::Down),
            _ => return false,
        };
        let Ok((_, PaneId::Terminal(id))) = get_focused_pane_info() else {
            return false;
        };
        let Some(info) = get_pane_info(PaneId::Terminal(id)) else {
            return false;
        };
        let lines = lines_for(amount, info.pane_content_rows);
        if let Some(flush) = self.animator.request(id, direction, lines) {
            apply(flush);
        }
        self.schedule();
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        if self.permissions_granted {
            println!("zjsmooth-scroll: permissions granted — you can close this pane");
        } else {
            println!("zjsmooth-scroll: waiting for permissions");
        }
    }
}
