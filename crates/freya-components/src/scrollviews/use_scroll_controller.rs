use std::time::{
    Duration,
    Instant,
};

use freya_core::prelude::*;
use torin::prelude::{
    CursorPoint,
    Direction,
};

use crate::scrollviews::{
    shared::get_corrected_scroll_position,
    velocity_tracker,
};

/// Logical scroll position in pixels.
pub type ScrollPoint = euclid::Point2D<f64, ()>;

/// Logical content or viewport size in pixels.
pub type ScrollSize = euclid::Size2D<f64, ()>;

/// Logical scroll movement or velocity.
pub type ScrollVector = euclid::Vector2D<f64, ()>;

/// Where along an axis a scroll should land, the beginning or the end.
#[derive(Default, PartialEq, Eq)]
pub enum ScrollPosition {
    #[default]
    Start,
    End,
}

impl ScrollPosition {
    /// Scroll offset in pixels of this position.
    fn offset(&self) -> f64 {
        match self {
            Self::Start => 0.,
            Self::End => ScrollController::END,
        }
    }
}

/// Initial configuration for a [`ScrollController`] created with [`use_scroll_controller`].
#[derive(Default)]
pub struct ScrollConfig {
    /// Where the vertical axis starts scrolled to when first laid out.
    pub default_vertical_position: ScrollPosition,
    /// Where the horizontal axis starts scrolled to when first laid out.
    pub default_horizontal_position: ScrollPosition,
}

/// Handle to drive a scrollview programmatically.
///
/// By default a scrollview owns its scroll position and only the user can move it, through the
/// wheel, the scrollbar, arrow keys or dragging. A [`ScrollController`] lets your own code read and
/// change that position instead. Create one with [`use_scroll_controller`] and hand it to a
/// scrollview through its `new_controlled` constructor.
///
/// Some cases where a controller is needed:
///
/// - Jumping to the top or bottom in response to an action, for example scrolling a chat to the
///   newest message after sending one.
/// - Keeping several scrollviews in sync, like a diff view with two panes that move together.
/// - Reading the current scroll position to drive something else, such as a "scroll to top" button
///   that only appears once the user has scrolled down.
///
/// # Scrolling from code
///
/// [`scroll_to`](ScrollController::scroll_to) jumps to the start or end of an axis, with the end
/// resolved against the content on the next layout. This is the common way to snap a list to its
/// top or bottom.
///
/// ```rust
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     let mut scroll_controller = use_scroll_controller(ScrollConfig::default);
///
///     rect()
///         .child(
///             Button::new()
///                 .on_press(move |_| {
///                     scroll_controller.scroll_to(ScrollPosition::End, Direction::Vertical);
///                 })
///                 .child("Scroll to bottom"),
///         )
///         .child(
///             ScrollView::new_controlled(scroll_controller)
///                 .children((0..100).map(|i| label().key(i).text(format!("Item {i}")))),
///         )
/// }
/// ```
///
/// For an exact pixel position use [`scroll_to_y`](ScrollController::scroll_to_y) or
/// [`scroll_to_x`](ScrollController::scroll_to_x). The current position is available by converting
/// the controller into a `(f64, f64)` tuple of `(x, y)` pixels, or calling
/// [`position`](ScrollController::position).
///
/// # Animated scrolling
///
/// Scrolling to a position is instant by default. To animate, call
/// [`animate_from`](ScrollController::animate_from) with the current position before setting
/// the target offset.
///
/// ```rust
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     let mut scroll_controller = use_scroll_controller(ScrollConfig::default);
///
///     rect()
///         .child(
///             Button::new()
///                 .on_press(move |_| {
///                     let current = scroll_controller.position();
///                     scroll_controller.animate_from(current);
///                     scroll_controller.scroll_to_y(500.);
///                 })
///                 .child("Animate scroll"),
///         )
///         .child(
///             ScrollView::new_controlled(scroll_controller)
///                 .children((0..100).map(|i| label().key(i).text(format!("Item {i}")))),
///         )
/// }
/// ```
///
/// # Keeping scrollviews in sync
///
/// Pass the same [`ScrollController`] to several scrollviews to share a single scroll position.
/// Moving any of them moves the rest.
///
/// ```rust
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     let scroll_controller = use_scroll_controller(ScrollConfig::default);
///
///     rect()
///         .horizontal()
///         .spacing(6.)
///         .child(
///             ScrollView::new_controlled(scroll_controller)
///                 .width(Size::flex(1.))
///                 .children((0..30).map(|i| label().key(i).text(format!("Left {i}")))),
///         )
///         .child(
///             ScrollView::new_controlled(scroll_controller)
///                 .width(Size::flex(1.))
///                 .children((0..30).map(|i| label().key(i).text(format!("Right {i}")))),
///         )
/// }
/// ```
///
/// # Starting position
///
/// The [`ScrollConfig`] passed to [`use_scroll_controller`] also decides where each axis starts.
/// Set [`default_vertical_position`](ScrollConfig::default_vertical_position) to
/// [`ScrollPosition::End`] to open a list already scrolled to the bottom.
///
/// ```rust
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     let scroll_controller = use_scroll_controller(|| ScrollConfig {
///         default_vertical_position: ScrollPosition::End,
///         ..Default::default()
///     });
///
///     ScrollView::new_controlled(scroll_controller)
///         .children((0..100).map(|i| label().key(i).text(format!("Item {i}"))))
/// }
/// ```
#[derive(PartialEq, Clone, Copy)]
pub struct ScrollController {
    pub(crate) scroll: State<(f64, f64)>,
    pub bounds: State<Option<(ScrollSize, ScrollSize)>>,
    pub(crate) damp: State<SmoothDamp>,
    pub(crate) drag: State<Drag>,
    pub(crate) task: State<Option<TaskHandle>>,
}

impl From<ScrollController> for (f64, f64) {
    /// Reads the current `(x, y)` scroll position in pixels.
    fn from(val: ScrollController) -> Self {
        *val.scroll.read()
    }
}

impl ScrollController {
    /// Offset of an axis scrolled to its end, resolved against the content size on the next layout.
    const END: f64 = f64::INFINITY;

    /// Creates a controller starting at the scroll position `(x, y)`.
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            scroll: State::create((x, y)),
            bounds: State::create(None),
            damp: State::create(SmoothDamp::new()),
            drag: State::create(Drag::default()),
            task: State::create(None),
        }
    }

    /// Updates the content and viewport bounds used to clamp scroll positions.
    pub fn apply_layout(&mut self, content_size: ScrollSize, viewport_size: ScrollSize) {
        self.bounds
            .set_if_modified(Some((content_size, viewport_size)));

        let (x, y) = *self.scroll.peek();
        self.scroll_to_x(x);
        self.scroll_to_y(y);
    }

    /// Reads the current scroll position in pixels.
    pub fn position(self) -> ScrollPoint {
        let (x, y) = self.into();
        ScrollPoint::new(x, y)
    }

    /// Scrolls the horizontal axis to `to` pixels. Returns whether the position actually changed.
    pub fn scroll_to_x(&mut self, to: f64) -> bool {
        let to = self.bounded_position(to, Direction::Horizontal);
        let changed = self.scroll.peek().0 != to;
        if changed {
            self.scroll.write().0 = to;
        }
        changed
    }

    /// Scrolls the vertical axis to `to` pixels. Returns whether the position actually changed.
    pub fn scroll_to_y(&mut self, to: f64) -> bool {
        let to = self.bounded_position(to, Direction::Vertical);
        let changed = self.scroll.peek().1 != to;
        if changed {
            self.scroll.write().1 = to;
        }
        changed
    }

    fn bounded_position(&self, position: f64, direction: Direction) -> f64 {
        let Some((content_size, viewport_size)) = *self.bounds.peek() else {
            return position;
        };

        let (content_size, viewport_size) = match direction {
            Direction::Horizontal => (content_size.width, viewport_size.width),
            Direction::Vertical => (content_size.height, viewport_size.height),
        };
        get_corrected_scroll_position(content_size, viewport_size, position)
    }

    /// Scrolls `scroll_direction` to `scroll_position`.
    pub fn scroll_to(&mut self, scroll_position: ScrollPosition, scroll_direction: Direction) {
        let to = scroll_position.offset();
        match scroll_direction {
            Direction::Vertical => self.scroll_to_y(to),
            Direction::Horizontal => self.scroll_to_x(to),
        };
    }
}

/// Creates a [`ScrollController`], configured by the returned [`ScrollConfig`].
pub fn use_scroll_controller(config: impl FnOnce() -> ScrollConfig) -> ScrollController {
    use_hook(|| {
        let config = config();

        ScrollController::new(
            config.default_horizontal_position.offset(),
            config.default_vertical_position.offset(),
        )
    })
}

/// Distance under which the animation is close enough to snap, in pixels.
const SETTLE_DISTANCE: f64 = 0.5;

/// Speed under which the animation is slow enough to stop, in pixels per second.
const SETTLE_SPEED: f64 = 20.0;

/// Slowest drag release speed that still starts a fling, in pixels per second.
const FLING_MIN_SPEED: f64 = 50.0;

/// Fastest drag release speed, in pixels per second.
const FLING_MAX_SPEED: f64 = 8000.0;

/// Minimum sample interval for touch events delivered together.
/// 120 is rather a workaround right now, its requires an integration that winit doesnt expose yet.
const DRAG_MIN_SAMPLE_TIME: f64 = 1.0 / 120.0;

/// Touch samples closer in time than this are merged into one.
const SAMPLE_MERGE_TIME: Duration = Duration::from_millis(1);

/// Maximum time since the last drag movement that still allows a fling.
const FLING_RELEASE_TIMEOUT: Duration = Duration::from_millis(100);

/// Scrolling feel of a [`TargetPlatform`].
pub(crate) trait ScrollFeel {
    /// Seconds wheel and keyboard scrolls take to reach their destination.
    fn scroll_smoothing_time(&self) -> f64;
    /// Seconds a fling takes to stop, which also scales how far it travels.
    fn scroll_fling_time(&self) -> f64;
}

impl ScrollFeel for TargetPlatform {
    fn scroll_smoothing_time(&self) -> f64 {
        if self.is_mobile() { 0.1 } else { 0.06 }
    }

    fn scroll_fling_time(&self) -> f64 {
        if self.is_mobile() { 0.35 } else { 0.5 }
    }
}

/// Moves a value towards a target with a smooth and continuous animation.
#[derive(Clone, Copy, Default)]
pub(crate) struct SmoothDamp {
    origin: ScrollPoint,
    position: ScrollPoint,
    velocity: ScrollVector,
    smooth_time: f64,
    curve: Option<FlingCurve>,
}

/// How touch flings coast: along `OverScroller`'s spline, with a distance and duration for each
/// release speed.
///
/// On Android, touch flings follow Android's own with [`TouchFling::ANDROID`]. Provide another one
/// as a root context to change how flings coast, on any platform:
///
/// ```rust, no_run
/// # use freya::prelude::*;
/// fn app() -> impl IntoElement {
///     use_hook(|| {
///         provide_root_context(TouchFling {
///             law: |speed| (speed * 0.5, 1.0),
///             ..TouchFling::ANDROID
///         })
///     });
///     ScrollView::new().child("Hello, World!")
/// }
/// ```
#[derive(Clone, Copy)]
pub struct TouchFling {
    /// Distance in pixels and duration in seconds of a fling, for its release speed on one axis in
    /// pixels per second.
    pub law: fn(f64) -> (f64, f64),
    /// Shape of the spline, as `OverScroller`'s `INFLEXION`, `START_TENSION` and `END_TENSION`.
    pub inflexion: f64,
    pub start_tension: f64,
    pub end_tension: f64,
}

impl TouchFling {
    /// Android's fling, as its `OverScroller`.
    pub const ANDROID: Self = Self {
        law: android_fling,
        inflexion: 0.35,
        start_tension: 0.5,
        end_tension: 1.0,
    };

    fn get() -> Option<Self> {
        try_consume_root_context::<Self>()
            .or_else(|| (TargetPlatform::get() == TargetPlatform::Android).then_some(Self::ANDROID))
    }
}

/// `OverScroller`'s fling distance and duration for a release speed, with Android's friction
/// (`ViewConfiguration.getScrollFriction()`) and deceleration rate, at 160 dpi.
fn android_fling(speed: f64) -> (f64, f64) {
    const INFLEXION: f64 = 0.35;
    let physical_coefficient = 9.80665 * 39.37 * 160.0 * 0.84;
    let friction = 0.015 * physical_coefficient;
    let deceleration_rate = 0.78f64.ln() / 0.9f64.ln();
    let l = (INFLEXION * speed.abs() / friction).ln();
    let duration = (l / (deceleration_rate - 1.0)).exp();
    let distance = friction * (deceleration_rate / (deceleration_rate - 1.0) * l).exp();
    (distance, duration)
}

/// A touch fling along `OverScroller`'s spline, each axis on its own.
#[derive(Clone, Copy)]
struct FlingCurve {
    from: ScrollPoint,
    /// The whole fling, which can go past the end of the content.
    delta: ScrollVector,
    /// Where it stops: `from + delta` held to the content.
    end: ScrollPoint,
    /// Duration of each axis in seconds, 0 for an axis that does not fling.
    duration: ScrollVector,
    elapsed: f64,
    spline: Spline,
}

impl FlingCurve {
    /// Position and velocity after `elapsed`, and whether both axes finished.
    fn sample(&self) -> (ScrollPoint, ScrollVector, bool) {
        let axis = |from: f64, delta: f64, end: f64, duration: f64| {
            if duration <= 0.0 {
                return (end, 0.0, true);
            }
            let progress = (self.elapsed / duration).min(1.0);
            let (distance, speed) = self.spline.at(progress);
            let position = (from + delta * distance).clamp(from.min(end), from.max(end));
            (position, delta * speed / duration, progress >= 1.0)
        };
        let (x, velocity_x, done_x) = axis(self.from.x, self.delta.x, self.end.x, self.duration.x);
        let (y, velocity_y, done_y) = axis(self.from.y, self.delta.y, self.end.y, self.duration.y);
        (
            ScrollPoint::new(x, y),
            ScrollVector::new(velocity_x, velocity_y),
            done_x && done_y,
        )
    }
}

/// `OverScroller`'s `SPLINE_POSITION`: a cubic spline tabled at 100 points, as Android does.
#[derive(Clone, Copy)]
struct Spline([f64; Spline::POINTS + 1]);

impl Spline {
    const POINTS: usize = 100;

    fn new(fling: &TouchFling) -> Self {
        let p1 = fling.start_tension * fling.inflexion;
        let p2 = 1.0 - fling.end_tension * (1.0 - fling.inflexion);
        let mut table = [0.0; Self::POINTS + 1];
        let mut x_min = 0.0;
        for (i, slot) in table.iter_mut().take(Self::POINTS).enumerate() {
            let alpha = i as f64 / Self::POINTS as f64;
            let mut x_max = 1.0;
            let (mut x, mut coef);
            loop {
                x = x_min + (x_max - x_min) / 2.0;
                coef = 3.0 * x * (1.0 - x);
                let tx = coef * ((1.0 - x) * p1 + x * p2) + x * x * x;
                if (tx - alpha).abs() < 1e-5 {
                    break;
                }
                if tx > alpha {
                    x_max = x;
                } else {
                    x_min = x;
                }
            }
            *slot = coef * ((1.0 - x) * fling.start_tension + x) + x * x * x;
        }
        table[Self::POINTS] = 1.0;
        Self(table)
    }

    /// The share of the distance covered at `progress`, and its slope, interpolated as Android.
    fn at(&self, progress: f64) -> (f64, f64) {
        let points = Self::POINTS as f64;
        let progress = progress.clamp(0.0, 1.0);
        let index = ((points * progress) as usize).min(Self::POINTS - 1);
        let (t_inf, t_sup) = (index as f64 / points, (index + 1) as f64 / points);
        let (d_inf, d_sup) = (self.0[index], self.0[index + 1]);
        let slope = (d_sup - d_inf) / (t_sup - t_inf);
        (d_inf + (progress - t_inf) * slope, slope)
    }
}

impl SmoothDamp {
    pub(crate) fn new() -> Self {
        Self {
            origin: ScrollPoint::zero(),
            position: ScrollPoint::zero(),
            velocity: ScrollVector::zero(),
            smooth_time: TargetPlatform::Unknown.scroll_smoothing_time(),
            curve: None,
        }
    }

    fn absolute_position(&self) -> ScrollPoint {
        self.origin + self.position.to_vector()
    }

    /// Returns whether it has settled onto `target`.
    fn advance(&mut self, target: ScrollPoint, elapsed_seconds: f64) -> bool {
        if let Some(mut curve) = self.curve.take() {
            // A scroll by code moved the target elsewhere, so it smooths towards it instead.
            if (curve.end - target).length() < 1.0 {
                curve.elapsed += elapsed_seconds;
                let (position, velocity, done) = curve.sample();
                if done || (position - curve.end).length() < SETTLE_DISTANCE {
                    self.position = (target - self.origin).to_point();
                    self.velocity = ScrollVector::zero();
                    return true;
                }
                self.position = (position - self.origin).to_point();
                self.velocity = velocity;
                self.curve = Some(curve);
                return false;
            }
        }
        let target = (target - self.origin).to_point();
        let omega = 2.0 / self.smooth_time;
        let decay = (-omega * elapsed_seconds).exp();
        let change = self.position - target;
        let linear_term = (self.velocity + change * omega) * elapsed_seconds;

        let velocity = (self.velocity - linear_term * omega) * decay;
        let position = target + (change + linear_term) * decay;

        if (target - position).length() < SETTLE_DISTANCE && velocity.length() < SETTLE_SPEED {
            self.position = target;
            self.velocity = ScrollVector::zero();
            return true;
        }

        self.position = position;
        self.velocity = velocity;
        false
    }
}

/// Velocity tracked while the content is dragged, to fling with on release.
#[derive(Clone)]
pub(crate) struct Drag {
    velocity: ScrollVector,
    last_move: Instant,
    /// Touch samples: when each happened and where the finger was, flipped to scroll coordinates.
    samples: Vec<(Instant, ScrollVector)>,
}

impl Default for Drag {
    fn default() -> Self {
        Self {
            velocity: ScrollVector::zero(),
            last_move: Instant::now(),
            samples: Vec::new(),
        }
    }
}

impl Drag {
    fn track(&mut self, delta: ScrollVector) {
        let now = Instant::now();
        let elapsed_seconds = now
            .duration_since(self.last_move)
            .as_secs_f64()
            .max(DRAG_MIN_SAMPLE_TIME);

        let velocity = (delta / elapsed_seconds).with_max_length(FLING_MAX_SPEED);
        self.velocity = self.velocity.lerp(velocity, 0.5);
        self.last_move = now;
    }

    fn sample(&mut self, location: CursorPoint, time: Instant) {
        let position = ScrollVector::new(-location.x, -location.y);
        // Moves delivered together, stamped with their arrival time, count as one.
        if let Some(last) = self.samples.last_mut()
            && time.saturating_duration_since(last.0) < SAMPLE_MERGE_TIME
        {
            *last = (time, position);
            return;
        }
        if self.samples.len() == velocity_tracker::HISTORY_SIZE {
            self.samples.remove(0);
        }
        self.samples.push((time, position));
    }

    /// Velocity of the touch samples at a release at `time`, `None` when it has none.
    fn touch_velocity(&self, time: Instant) -> Option<ScrollVector> {
        let (start, _) = *self.samples.first()?;
        let nanos = |at: Instant| at.saturating_duration_since(start).as_nanos() as i64;
        let fit = velocity_tracker::velocity(
            self.samples
                .iter()
                .map(|(at, offset)| (nanos(*at), offset.x, offset.y)),
            Some(nanos(time)),
        )?;
        Some(ScrollVector::new(
            fit.vx.clamp(-FLING_MAX_SPEED, FLING_MAX_SPEED),
            fit.vy.clamp(-FLING_MAX_SPEED, FLING_MAX_SPEED),
        ))
    }
}

/// Follows the target held by a [`ScrollController`].
impl ScrollController {
    /// Position to render, the animated one while a scroll animation is running.
    pub fn animated_position(&self, target: ScrollPoint) -> ScrollPoint {
        if self.task.read().is_some() {
            self.damp.read().absolute_position()
        } else {
            target
        }
    }

    /// Chases the controller position from `current`, keeping the current velocity.
    pub fn animate_from(&mut self, current: ScrollPoint) {
        self.start(current, None, TargetPlatform::get().scroll_smoothing_time());
    }

    fn start(&mut self, current: ScrollPoint, velocity: Option<ScrollVector>, smooth_time: f64) {
        let is_animating = self.task.peek().is_some();
        {
            let mut damp = self.damp.write();
            damp.smooth_time = smooth_time;
            if let Some(velocity) = velocity {
                damp.velocity = velocity;
            } else {
                damp.curve = None;
            }
            if !is_animating {
                damp.origin = current;
                damp.position = ScrollPoint::zero();
            }
        }
        if is_animating {
            return;
        }

        let ticker = RenderingTicker::get();
        let platform = Platform::get().current_window();
        let animation_clock = AnimationClock::get();
        let scroll_controller = *self;
        let mut damp = self.damp;
        let mut task = self.task;

        let animation_task = spawn(async move {
            platform.request_redraw();
            let mut previous_frame = Instant::now();

            loop {
                ticker.tick().await;

                let elapsed_seconds = animation_clock
                    .correct_elapsed_duration(previous_frame.elapsed())
                    .as_secs_f64();
                previous_frame = Instant::now();

                let target = scroll_controller.position();
                if damp.write().advance(target, elapsed_seconds) {
                    break;
                }

                platform.request_redraw();
            }

            task.write().take();
        });
        task.write().replace(animation_task);
    }

    /// Returns whether the gesture ended or was cancelled, so callers skip applying the scroll delta.
    pub(crate) fn scroll_gesture_phase(&mut self, phase: TouchPhase, delta: ScrollVector) -> bool {
        match phase {
            TouchPhase::Started => {
                self.stop();
                self.drag.set(Drag::default());
            }
            TouchPhase::Moved => self.drag.write().track(-delta),
            TouchPhase::Ended => {
                let bounds = *self.bounds.peek();
                if let Some((content, viewport)) = bounds {
                    self.release_drag(
                        self.animated_position(self.position()),
                        content,
                        viewport,
                        Instant::now(),
                    );
                }
                self.drag.set(Drag::default());
                return true;
            }
            TouchPhase::Cancelled => {
                self.stop();
                self.drag.set(Drag::default());
                return true;
            }
        }
        false
    }

    /// Freezes the animation and starts a drag from the momentum it caught.
    pub fn begin_drag(&mut self) {
        let caught_velocity = self.stop();
        self.drag.set(Drag {
            velocity: caught_velocity,
            ..Drag::default()
        });
    }

    /// Tracks a drag delta in scroll coordinates, positive toward the end.
    pub fn drag(&mut self, delta: ScrollVector) {
        self.stop();
        self.drag.write().track(delta);
    }

    /// Records where the dragging finger was at `time`, to fling at its velocity on release.
    pub fn track_touch(&mut self, location: CursorPoint, time: Instant) {
        self.drag.write().sample(location, time);
    }

    /// Ends a drag released at `time`, flinging when it was fast enough to be a flick and still
    /// moving.
    pub fn release_drag(
        &mut self,
        from: ScrollPoint,
        content: ScrollSize,
        viewport: ScrollSize,
        time: Instant,
    ) {
        let drag = self.drag.peek().clone();
        if !drag.samples.is_empty() {
            if let Some(velocity) = drag.touch_velocity(time) {
                match TouchFling::get() {
                    Some(fling) => self.fling_curve(from, velocity, fling, content, viewport),
                    None => self.fling(from, velocity, content, viewport),
                }
            }
            return;
        }
        if drag.last_move.elapsed() < FLING_RELEASE_TIMEOUT {
            self.fling(from, drag.velocity, content, viewport);
        }
    }

    /// Flings along `fling`'s curve, each axis on its own when faster than [`FLING_MIN_SPEED`].
    fn fling_curve(
        &mut self,
        from: ScrollPoint,
        velocity: ScrollVector,
        fling: TouchFling,
        content: ScrollSize,
        viewport: ScrollSize,
    ) {
        let axis = |speed: f64| {
            if speed.abs() > FLING_MIN_SPEED {
                let (distance, duration) = (fling.law)(speed.abs());
                (distance * speed.signum(), duration)
            } else {
                (0.0, 0.0)
            }
        };
        let ((delta_x, duration_x), (delta_y, duration_y)) = (axis(velocity.x), axis(velocity.y));
        if duration_x <= 0.0 && duration_y <= 0.0 {
            return;
        }

        let delta = ScrollVector::new(delta_x, delta_y);
        let projected = from + delta;
        let end = ScrollPoint::new(
            get_corrected_scroll_position(content.width, viewport.width, projected.x),
            get_corrected_scroll_position(content.height, viewport.height, projected.y),
        );
        self.damp.write().curve = Some(FlingCurve {
            from,
            delta,
            end,
            duration: ScrollVector::new(duration_x, duration_y),
            elapsed: 0.0,
            spline: Spline::new(&fling),
        });
        self.start(from, Some(velocity), duration_x.max(duration_y) / 3.0);
        self.scroll_to_x(end.x);
        self.scroll_to_y(end.y);
    }

    fn fling(
        &mut self,
        from: ScrollPoint,
        velocity: ScrollVector,
        content: ScrollSize,
        viewport: ScrollSize,
    ) {
        if velocity.length() < FLING_MIN_SPEED {
            return;
        }

        let projected = from + velocity * TargetPlatform::get().scroll_fling_time();
        let target_x = get_corrected_scroll_position(content.width, viewport.width, projected.x);
        let target_y = get_corrected_scroll_position(content.height, viewport.height, projected.y);

        self.start(
            from,
            Some(velocity),
            TargetPlatform::get().scroll_fling_time(),
        );
        self.scroll_to_x(target_x);
        self.scroll_to_y(target_y);
    }

    /// Freezes the scroll where it is, returning the velocity it was moving at.
    pub fn stop(&mut self) -> ScrollVector {
        if self.task.peek().is_some() {
            let task = self.task.write().take();
            if let Some(task) = task {
                task.cancel();
            }

            let position = self.damp.peek().absolute_position();
            self.scroll_to_x(position.x);
            self.scroll_to_y(position.y);
        }

        let velocity = self.damp.peek().velocity;
        if velocity != ScrollVector::zero() || self.damp.peek().curve.is_some() {
            let mut damp = self.damp.write();
            damp.velocity = ScrollVector::zero();
            damp.curve = None;
        }
        velocity
    }
}

#[cfg(test)]
mod tests {
    use std::time::{
        Duration,
        Instant,
    };

    use torin::prelude::CursorPoint;

    use super::{
        Drag,
        Spline,
        TouchFling,
        android_fling,
    };

    /// Moves delivered together carry nearly the same arrival time; read one by one they would
    /// give a huge speed.
    #[test]
    fn moves_delivered_together_count_as_one() {
        let start = Instant::now();
        let mut drag = Drag::default();
        for (micros, y) in [(0, 0.), (5, 8.), (8_000, 16.), (8_005, 24.)] {
            drag.sample(
                CursorPoint::new(0., y),
                start + Duration::from_micros(micros),
            );
        }
        let velocity = drag
            .touch_velocity(start + Duration::from_millis(12))
            .unwrap();
        assert!((velocity.y + 2000.).abs() < 1., "{velocity:?}");
    }

    /// `SPLINE_POSITION` of `OverScroller`, at a few points.
    #[test]
    fn android_spline_matches_overscroller() {
        let spline = Spline::new(&TouchFling::ANDROID);
        for (progress, share) in [(0.1, 0.274), (0.5, 0.858), (0.9, 0.996)] {
            let (at, _) = spline.at(progress);
            assert!((at - share).abs() < 2e-3, "{progress}: {at}");
        }
    }

    /// `SplineOverScroller`'s `getSplineFlingDistance` and `getSplineFlingDuration` (ms, truncated).
    #[test]
    fn android_fling_matches_overscroller() {
        for (speed, distance, duration_ms) in [
            (1000.0, 194.31, 555),
            (4000.0, 2156.95, 1540),
            (8000.0, 7186.36, 2566),
        ] {
            let (d, t) = android_fling(speed);
            assert!(
                (d - distance).abs() < distance * 1e-4,
                "{speed}: {d} vs {distance}"
            );
            assert_eq!((t * 1000.0) as i32, duration_ms, "{speed}");
        }
    }
}
