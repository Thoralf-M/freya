//! Touch velocity, ported from Android's `VelocityTracker` (AOSP
//! `frameworks/native/libs/input/VelocityTracker.cpp`), using its default strategy for touch:
//! an unweighted least-squares parabola (`LSQ2`).
//!
//! - The last [`HISTORY_SIZE`] samples are kept, and a sample at the same time as the newest
//!   replaces it.
//! - [`ASSUME_POINTER_STOPPED`] without a sample clears the history, mid-drag and at the release.
//! - The velocity is the slope at the newest sample of a least-squares parabola over the samples
//!   at most [`HORIZON`] older than it, of degree `min(2, samples - 1)`.

use std::collections::VecDeque;

/// `HISTORY_SIZE` of the least-squares strategy.
pub(crate) const HISTORY_SIZE: usize = 20;
/// `HORIZON` of the least-squares strategy, ns.
pub(crate) const HORIZON: i64 = 100_000_000;
/// `ASSUME_POINTER_STOPPED_TIME`, ns.
pub(crate) const ASSUME_POINTER_STOPPED: i64 = 40_000_000;

/// A velocity and what it was fitted on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    /// px/s per axis.
    pub vx: f64,
    pub vy: f64,
    /// Movements inside the horizon the fit used.
    pub samples: usize,
    /// Age of the oldest of them, ms.
    pub span_ms: f64,
}

/// The velocity of a finger that moved through `movements` (time in ns, x, y; oldest first)
/// and was lifted at `up` (ns), or `None` when it has none.
pub(crate) fn velocity(
    movements: impl IntoIterator<Item = (i64, f64, f64)>,
    up: Option<i64>,
) -> Option<Fit> {
    let mut ring: VecDeque<(i64, f64, f64)> = VecDeque::with_capacity(HISTORY_SIZE + 1);
    let mut last: Option<i64> = None;
    for m in movements {
        if last.is_some_and(|l| m.0 - l > ASSUME_POINTER_STOPPED) {
            ring.clear();
        }
        last = Some(m.0);
        if ring.back().is_some_and(|b| b.0 == m.0) {
            ring.pop_back();
        }
        ring.push_back(m);
        if ring.len() > HISTORY_SIZE {
            ring.pop_front();
        }
    }
    if let (Some(up), Some(l)) = (up, last)
        && up - l > ASSUME_POINTER_STOPPED
    {
        ring.clear();
    }

    let newest = ring.back()?.0;
    let mut t = Vec::with_capacity(ring.len());
    let mut x = Vec::with_capacity(ring.len());
    let mut y = Vec::with_capacity(ring.len());
    for &(time, px, py) in ring.iter().rev() {
        let age = newest - time;
        if age > HORIZON {
            break;
        }
        t.push(-age as f64 * 1e-9);
        x.push(px);
        y.push(py);
    }
    let m = t.len();
    let degree = 2.min(m - 1);
    let slope = |p: &[f64]| match degree {
        0 => None,
        1 => solve_least_squares_deg1(&t, p),
        _ => solve_unweighted_least_squares_deg2(&t, p),
    };
    Some(Fit {
        vx: slope(&x)?,
        vy: slope(&y)?,
        samples: m,
        span_ms: -t[m - 1] * 1e3,
    })
}

/// Android's `solveLeastSquares` for degree 1, which only runs on two samples.
fn solve_least_squares_deg1(t: &[f64], p: &[f64]) -> Option<f64> {
    let dt = t[0] - t[1];
    (dt != 0.0).then(|| (p[0] - p[1]) / dt)
}

/// Android's `solveUnweightedLeastSquaresDeg2`: fits `p = a t² + b t + c`
/// and returns `b`, the velocity at `t = 0`.
fn solve_unweighted_least_squares_deg2(t: &[f64], p: &[f64]) -> Option<f64> {
    let count = t.len() as f64;
    let (mut sxi, mut sxiyi, mut syi, mut sxi2, mut sxi3, mut sxi2yi, mut sxi4) =
        (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
    for (&xi, &yi) in t.iter().zip(p) {
        let xi2 = xi * xi;
        let xi3 = xi2 * xi;
        let xi4 = xi3 * xi;
        sxi += xi;
        sxi2 += xi2;
        sxiyi += xi * yi;
        sxi2yi += xi2 * yi;
        syi += yi;
        sxi3 += xi3;
        sxi4 += xi4;
    }
    let sxx = sxi2 - sxi * sxi / count;
    let sxy = sxiyi - sxi * syi / count;
    let sxx2 = sxi3 - sxi * sxi2 / count;
    let sx2y = sxi2yi - sxi2 * syi / count;
    let sx2x2 = sxi4 - sxi2 * sxi2 / count;
    let denominator = sxx * sx2x2 - sxx2 * sxx2;
    if denominator == 0.0 {
        return None;
    }
    Some((sxy * sx2x2 - sx2y * sxx2) / denominator)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: i64 = 1_000_000;

    /// `n` samples every `dt` ms of the position function `f(seconds)`.
    fn series(n: usize, dt: i64, f: impl Fn(f64) -> f64) -> Vec<(i64, f64, f64)> {
        (0..n as i64)
            .map(|i| (i * dt * MS, 0.0, f((i * dt) as f64 / 1e3)))
            .collect()
    }

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "{a} vs {b}");
    }

    #[test]
    fn constant_speed_gives_that_speed() {
        for (speed, dt) in [(1000.0, 8), (3000.0, 4), (-2500.0, 16), (8000.0, 8)] {
            let s = series(12, dt, |t| 500.0 + speed * t);
            let up = s.last().unwrap().0 + 4 * MS;
            let fit = velocity(s, Some(up)).unwrap();
            close(fit.vy, speed, speed.abs() * 1e-3);
            close(fit.vx, 0.0, 1e-3);
        }
    }

    #[test]
    fn accelerating_gives_end_speed() {
        // p = 2000 t², v(end) = 4000 t_end: a parabola, which LSQ2 fits exactly
        let s = series(13, 8, |t| 2000.0 * t * t);
        let t_end = 12.0 * 8.0 / 1e3;
        let fit = velocity(s, None).unwrap();
        close(fit.vy, 4000.0 * t_end, 4.0);
        assert_eq!(fit.samples, 13);
        close(fit.span_ms, 96.0, 1e-3);
    }

    #[test]
    fn only_the_last_100_ms_count() {
        // slow for 300 ms, then 112 ms at 2000 px/s: the slow part is out of the horizon
        let mut s = series(31, 10, |t| 100.0 * t);
        let (t0, p0) = (s.last().unwrap().0, s.last().unwrap().2);
        s.extend((1..=14).map(|i| (t0 + i * 8 * MS, 0.0, p0 + 2000.0 * (i * 8) as f64 / 1e3)));
        let fit = velocity(s, None).unwrap();
        close(fit.vy, 2000.0, 2.0);
        assert_eq!(fit.samples, 13);
        close(fit.span_ms, 96.0, 1e-3);
    }

    #[test]
    fn at_most_20_samples() {
        let s = series(40, 2, |t| 1500.0 * t);
        assert_eq!(velocity(s, None).unwrap().samples, HISTORY_SIZE);
    }

    #[test]
    fn held_still_before_the_up_gives_none() {
        let s = series(10, 8, |t| 3000.0 * t);
        let up = s.last().unwrap().0 + 41 * MS;
        assert_eq!(velocity(s.clone(), Some(up)), None);
        // 40 ms is still a fling
        let up = s.last().unwrap().0 + 40 * MS;
        assert!(velocity(s, Some(up)).is_some());
    }

    #[test]
    fn a_pause_mid_drag_starts_afresh() {
        // fast, a 50 ms gap, then two samples: only those two count
        let mut s = series(10, 8, |t| 5000.0 * t);
        let (t0, p0) = (s.last().unwrap().0, s.last().unwrap().2);
        s.push((t0 + 50 * MS, 0.0, p0));
        s.push((t0 + 58 * MS, 0.0, p0 + 4.0));
        let fit = velocity(s, None).unwrap();
        assert_eq!(fit.samples, 2);
        close(fit.vy, 500.0, 0.5);
    }

    #[test]
    fn one_sample_gives_none() {
        assert_eq!(velocity([(0, 1.0, 2.0)], Some(5 * MS)), None);
        assert_eq!(velocity([], None), None);
    }

    #[test]
    fn same_time_replaces_the_newest() {
        let s = [(0, 0.0, 0.0), (8 * MS, 0.0, 99.0), (8 * MS, 0.0, 8.0)];
        let fit = velocity(s, None).unwrap();
        assert_eq!(fit.samples, 2);
        close(fit.vy, 1000.0, 0.1);
    }

    /// Timing samples by when their batch arrived, instead of by their event time, reads a
    /// different speed for the same flick.
    #[test]
    fn arrival_jitter_does_not_change_the_speed() {
        // 120 Hz samples of a flick speeding up from 1500 to 3740 px/s
        let flick = series(15, 8, |t| 1500.0 * t + 10000.0 * t * t);
        let end = 1500.0 + 20000.0 * (14.0 * 8.0 / 1e3);
        close(velocity(flick.clone(), None).unwrap().vy, end, 2.0);
        // batches of 1 or 2 samples, each arriving 1 to 9 ms after its last event
        let by_arrival: Vec<f64> = [[2, 9, 1, 6], [8, 1, 4, 3], [5, 5, 9, 1]]
            .into_iter()
            .map(|delays| {
                let arrived: Vec<_> = flick
                    .chunks(2)
                    .enumerate()
                    .flat_map(|(i, c)| {
                        let at = c.last().unwrap().0 + delays[i % 4] * MS;
                        c.iter().map(move |&(_, x, y)| (at, x, y))
                    })
                    .collect();
                velocity(arrived, None).unwrap().vy
            })
            .collect();
        let (lo, hi) = by_arrival
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(hi / lo > 1.1, "arrival times read {by_arrival:?}");
    }

    /// Golden cases from AOSP `libs/input/tests/VelocityTracker_test.cpp`
    /// (LSQ2). Each list ends with its ACTION_UP, whose position Android
    /// ignores and whose time feeds the 40 ms stop rule.
    fn aosp(motions: &[(i64, f64, f64)]) -> Option<Fit> {
        let (up, moves) = motions.split_last().unwrap();
        velocity(moves.iter().copied(), Some(up.0))
    }

    fn near(actual: f64, target: f64, fraction: f64) {
        let tolerance = if target == 0.0 {
            1e-6
        } else {
            (target * fraction).abs()
        };
        assert!((actual - target).abs() <= tolerance, "{actual} vs {target}");
    }

    #[test]
    fn aosp_sailfish_fling_up_slow_1() {
        let fit = aosp(&[
            (235089067457000, 528.00, 983.00),
            (235089084684000, 527.00, 981.00),
            (235089093349000, 527.00, 977.00),
            (235089095677625, 527.00, 975.93),
            (235089101859000, 527.00, 970.00),
            (235089110378000, 528.00, 960.00),
            (235089112497111, 528.25, 957.51),
            (235089118760000, 531.00, 946.00),
            (235089126686000, 535.00, 931.00),
            (235089129316820, 536.33, 926.02),
            (235089135199000, 540.00, 914.00),
            (235089144297000, 546.00, 896.00),
            (235089146136443, 547.21, 892.36),
            (235089152923000, 553.00, 877.00),
            (235089160784000, 559.00, 851.00),
            (235089162955851, 560.66, 843.82),
            (235089162955851, 560.66, 843.82),
        ])
        .unwrap();
        near(fit.vx, 951.698181, 1e-3);
        near(fit.vy, -3044.966064, 1e-3);
    }

    #[test]
    fn aosp_sailfish_fling_up_slow_2() {
        let fit = aosp(&[
            (235110560704000, 522.00, 1107.00),
            (235110575764000, 522.00, 1107.00),
            (235110584385000, 522.00, 1107.00),
            (235110588421179, 521.52, 1106.52),
            (235110592830000, 521.00, 1106.00),
            (235110601385000, 520.00, 1104.00),
            (235110605088160, 519.14, 1102.27),
            (235110609952000, 518.00, 1100.00),
            (235110618353000, 517.00, 1093.00),
            (235110621755146, 516.60, 1090.17),
            (235110627010000, 517.00, 1081.00),
            (235110634785000, 518.00, 1063.00),
            (235110638422450, 518.87, 1052.58),
            (235110643161000, 520.00, 1039.00),
            (235110651767000, 524.00, 1011.00),
            (235110655089581, 525.54, 1000.19),
            (235110660368000, 530.00, 980.00),
            (235110660368000, 530.00, 980.00),
        ])
        .unwrap();
        near(fit.vy, -3455.094238, 1e-3);
    }

    #[test]
    fn aosp_sailfish_fling_up_fast_1() {
        let fit = aosp(&[
            (920922149000, 561.00, 1412.00),
            (920930185000, 559.00, 1377.00),
            (920930262463, 558.98, 1376.66),
            (920938547000, 559.00, 1371.00),
            (920947096857, 562.91, 1342.68),
            (920947302000, 563.00, 1342.00),
            (920955502000, 577.00, 1272.00),
            (920963931021, 596.87, 1190.54),
            (920963987000, 597.00, 1190.00),
            (920972530000, 631.00, 1093.00),
            (920980765511, 671.31, 994.68),
            (920980906000, 672.00, 993.00),
            (920989261000, 715.00, 903.00),
            (920989261000, 715.00, 903.00),
        ])
        .unwrap();
        near(fit.vx, 5991.866699, 1e-3);
        near(fit.vy, -15093.995117, 1e-3);
    }

    #[test]
    fn aosp_sailfish_fling_down_fast_1() {
        let fit = aosp(&[
            (235762352849000, 467.00, 286.00),
            (235762360250000, 443.00, 344.00),
            (235762362787412, 434.77, 363.89),
            (235762368807000, 438.00, 359.00),
            (235762377220000, 425.00, 423.00),
            (235762379608561, 421.31, 441.17),
            (235762385698000, 412.00, 528.00),
            (235762394133000, 406.00, 648.00),
            (235762396429369, 404.37, 680.67),
            (235762396429369, 404.37, 680.67),
        ])
        .unwrap();
        near(fit.vy, 16064.685547, 1e-3);
    }

    #[test]
    fn aosp_delay_before_action_up() {
        let short = [
            (0, 10.0, 0.0),
            (10 * MS, 20.0, 0.0),
            (20 * MS, 30.0, 0.0),
            (30 * MS, 30.0, 0.0),
        ];
        near(aosp(&short).unwrap().vx, 1000.0, 1e-3);
        let long = [
            (0, 10.0, 0.0),
            (10 * MS, 20.0, 0.0),
            (20 * MS, 30.0, 0.0),
            (3000 * MS, 30.0, 0.0),
        ];
        assert_eq!(aosp(&long), None);
    }

    #[test]
    fn aosp_quadratic() {
        // QUADRATIC_VELOCITY_TOLERANCE, 0.001 %
        for (p, v) in [
            ([1.0, 1.0, 1.0], 0.0),
            ([-2.0, -1.0, 0.0], 1e3),
            ([1.0, 4.0, 8.0], 4.5e3),
            ([1.0, 4.0, 9.0], 6e3),
            ([4.0, 1.0, 0.0], 0.0),
        ] {
            let m = [
                (0, p[0], p[0]),
                (MS, p[1], p[1]),
                (2 * MS, p[2], p[2]),
                (2 * MS, p[2], p[2]),
            ];
            let fit = aosp(&m).unwrap();
            near(fit.vx, v, 1e-5);
            near(fit.vy, v, 1e-5);
        }
    }
}
