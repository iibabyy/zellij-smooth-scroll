#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    Quadratic,
    Cubic,
    Sine,
}

impl Easing {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "linear" => Some(Easing::Linear),
            "quadratic" => Some(Easing::Quadratic),
            "cubic" => Some(Easing::Cubic),
            "sine" => Some(Easing::Sine),
            _ => None,
        }
    }

    pub fn apply(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::Quadratic => 1.0 - (1.0 - t).powi(2),
            Easing::Cubic => 1.0 - (1.0 - t).powi(3),
            Easing::Sine => (t * std::f64::consts::FRAC_PI_2).sin(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    HalfPage,
    Page,
}

pub fn lines_for(amount: Amount, rows: usize) -> usize {
    let r = rows.max(1);
    match amount {
        Amount::HalfPage => (r - 1) / 2,
        Amount::Page => r - 1,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scroll<P> {
    pub pane: P,
    pub direction: Direction,
    pub lines: usize,
}

#[derive(Debug, Clone)]
struct Active<P> {
    pane: P,
    direction: Direction,
    total: usize,
    done: usize,
    elapsed: f64,
}

#[derive(Debug, Clone)]
pub struct Animator<P> {
    duration: f64,
    easing: Easing,
    active: Option<Active<P>>,
}

impl<P: Copy + PartialEq> Animator<P> {
    pub fn new(duration_ms: u64, easing: Easing) -> Self {
        Animator {
            duration: duration_ms as f64 / 1000.0,
            easing,
            active: None,
        }
    }

    pub fn is_animating(&self) -> bool {
        self.active.is_some()
    }

    /// Starts or retargets an animation. Returns lines that must be scrolled
    /// immediately (the flushed remainder of a conflicting animation).
    pub fn request(&mut self, pane: P, direction: Direction, lines: usize) -> Option<Scroll<P>> {
        let mut flushed = None;
        let mut carried = 0;
        if let Some(a) = self.active.take() {
            let remaining = a.total - a.done;
            if a.pane == pane && a.direction == direction {
                carried = remaining;
            } else if remaining > 0 {
                flushed = Some(Scroll {
                    pane: a.pane,
                    direction: a.direction,
                    lines: remaining,
                });
            }
        }
        let total = carried + lines;
        if total > 0 {
            self.active = Some(Active {
                pane,
                direction,
                total,
                done: 0,
                elapsed: 0.0,
            });
        }
        flushed
    }

    /// Advances the animation by `elapsed_secs` and returns the lines to scroll now.
    pub fn tick(&mut self, elapsed_secs: f64) -> Option<Scroll<P>> {
        let a = self.active.as_mut()?;
        a.elapsed += elapsed_secs.max(0.0);
        let progress = if self.duration <= 0.0 {
            1.0
        } else {
            (a.elapsed / self.duration).min(1.0)
        };
        let target = if progress >= 1.0 {
            a.total
        } else {
            ((a.total as f64 * self.easing.apply(progress)).round() as usize).min(a.total)
        };
        let lines = target.saturating_sub(a.done);
        a.done += lines;
        let out = Scroll {
            pane: a.pane,
            direction: a.direction,
            lines,
        };
        if a.done >= a.total {
            self.active = None;
        }
        if lines > 0 {
            Some(out)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Easing; 4] = [Easing::Linear, Easing::Quadratic, Easing::Cubic, Easing::Sine];

    fn run(a: &mut Animator<u32>, frame: f64, max_ticks: usize) -> Vec<usize> {
        let mut v = vec![];
        for _ in 0..max_ticks {
            if !a.is_animating() {
                break;
            }
            v.push(a.tick(frame).map_or(0, |s| s.lines));
        }
        v
    }

    #[test]
    fn linear_sums_to_total_and_is_monotonic() {
        let mut a = Animator::new(160, Easing::Linear);
        assert!(a.request(1, Direction::Up, 24).is_none());
        let ticks = run(&mut a, 0.016, 100);
        assert_eq!(ticks.iter().sum::<usize>(), 24);
        assert!(ticks.len() >= 10);
        assert!(!a.is_animating());
        let mut done = 0;
        for l in ticks {
            done += l;
            assert!(done <= 24);
        }
    }

    #[test]
    fn easings_endpoints_and_monotonic() {
        for e in ALL {
            assert_eq!(e.apply(0.0), 0.0);
            assert!((e.apply(1.0) - 1.0).abs() < 1e-12);
            let mut prev = 0.0;
            for i in 0..=1000 {
                let v = e.apply(i as f64 / 1000.0);
                assert!(v >= prev, "{:?} not monotonic", e);
                prev = v;
            }
        }
    }

    #[test]
    fn same_direction_retarget() {
        let mut a = Animator::new(160, Easing::Linear);
        a.request(1, Direction::Down, 20);
        let mut emitted = 0;
        for _ in 0..4 {
            emitted += a.tick(0.016).map_or(0, |s| s.lines);
        }
        assert!(emitted > 0 && emitted < 20);
        assert!(a.request(1, Direction::Down, 12).is_none());
        emitted += run(&mut a, 0.016, 100).iter().sum::<usize>();
        assert_eq!(emitted, 32);
    }

    #[test]
    fn opposite_direction_flushes() {
        let mut a = Animator::new(160, Easing::Linear);
        a.request(1, Direction::Up, 20);
        let mut emitted = 0;
        for _ in 0..3 {
            emitted += a.tick(0.016).map_or(0, |s| s.lines);
        }
        let flush = a.request(1, Direction::Down, 10).unwrap();
        assert_eq!(flush.direction, Direction::Up);
        assert_eq!(flush.lines, 20 - emitted);
        let ticks = run(&mut a, 0.016, 100);
        assert_eq!(ticks.iter().sum::<usize>(), 10);
        assert!(ticks.len() > 1);
    }

    #[test]
    fn different_pane_flushes() {
        let mut a = Animator::new(160, Easing::Linear);
        a.request(1, Direction::Up, 20);
        let flush = a.request(2, Direction::Up, 5).unwrap();
        assert_eq!((flush.pane, flush.lines), (1, 20));
    }

    #[test]
    fn zero_duration_single_tick() {
        let mut a = Animator::new(0, Easing::Quadratic);
        a.request(1, Direction::Up, 17);
        let s = a.tick(0.016).unwrap();
        assert_eq!(s.lines, 17);
        assert!(!a.is_animating());
    }

    #[test]
    fn line_math_matches_native() {
        for (rows, half, page) in [(0, 0, 0), (1, 0, 0), (2, 0, 1), (25, 12, 24)] {
            assert_eq!(lines_for(Amount::HalfPage, rows), half);
            assert_eq!(lines_for(Amount::Page, rows), page);
        }
    }
}
