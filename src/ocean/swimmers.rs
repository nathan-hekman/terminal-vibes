//! Original swimmers. All paths use local coordinates, with the nose on the left.
//! Deform the entire drawing (including the markings) along the same moving spine.
use super::{Canvas, Color, Point, bezier};
use std::f32::consts::TAU;

const INK: Color = [4, 21, 37];
const ICE: Color = [168, 230, 224];
const GLINT: Color = [231, 255, 229];

struct Pose {
    at: Point,
    scale: f32,
    pitch: f32,
    phase: f32,
    // Vertical strokes in cetaceans, foreshortened lateral strokes in fish.
    vertical: bool,
    facing: f32,
}

impl Pose {
    fn p(&self, (x, y): Point) -> Point {
        let u = ((x + 32.) / 143.).clamp(0., 1.);
        let wave = self.phase - 3.6 * u;
        let (swim, tilt) = wave.sin_cos();
        let (x, y) = if self.vertical {
            (x - 6. * u * u * swim.abs(), y + u * u * 22. * swim)
        } else {
            (
                x - u * u * (9. + 9. * tilt),
                y * (1. + 0.13 * u * swim) + u * u * 6. * swim,
            )
        };
        let (s, c) = self.pitch.sin_cos();
        (
            self.at.0 + self.facing * self.scale * (c * x - s * y),
            self.at.1 + 0.75 * self.scale * (c * y + s * x),
        )
    }
    fn shape(&self, c: &mut Canvas, pts: &[Point], color: Color, alpha: f32) {
        let path: Vec<_> = bezier(pts).into_iter().map(|p| self.p(p)).collect();
        c.fill(&path, color, alpha);
        c.line(&path, color, alpha * 0.55);
    }
    fn line(&self, c: &mut Canvas, pts: &[Point], color: Color, alpha: f32) {
        c.line(
            &bezier(pts)
                .into_iter()
                .map(|p| self.p(p))
                .collect::<Vec<_>>(),
            color,
            alpha,
        );
    }
    fn dot(&self, c: &mut Canvas, pt: Point, r: f32, color: Color, alpha: f32) {
        c.glow(self.p(pt), (r * self.scale).max(0.95), color, alpha);
    }
    fn eye(&self, c: &mut Canvas, pt: Point, r: f32) {
        self.dot(c, pt, r * 1.8, ICE, 0.7);
        self.dot(c, pt, r * 1.2, INK, 1.);
        self.dot(c, pt, r, INK, 1.);
        self.dot(c, (pt.0 - r * 0.24, pt.1 - r * 0.33), r * 0.39, GLINT, 1.);
    }
}

// A distant school banks before the lead swimmer. Small fish catch light in turn.
fn shoal(c: &mut Canvas, t: f32, height: f32) {
    for j in 0..15 {
        let i = j as f32;
        let depth = (i * 31.2).sin();
        let x = (365. + 9. * i + 15. * depth - 5.8 * t).rem_euclid(390.) - 30.;
        let y = height + (1.42 * i).cos() * 8. + (0.8 * t + i * 0.3).sin() * 3. + 0.03 * x;
        let r = 2.7 + depth;
        let a = 0.22 + 0.1 * (t * 1.3 + i * 0.52).sin();
        let flip = 1.2 * (5. * t + i).sin();
        c.fill(
            &[
                (x - r, y),
                (x, y - 1.),
                (x + r, y),
                (x + r + 1.7, y - flip),
                (x + r + 1.7, y + flip),
                (x + r, y),
                (x, y + 1.),
            ],
            ICE,
            a,
        );
        c.line(&[(x - r, y), (x, y - 0.55), (x + r, y)], GLINT, a);
    }
}

pub(super) fn shark(c: &mut Canvas, t: f32) {
    shoal(c, t, 100.);
    let phase = t * 2.45;
    let p = Pose {
        at: (
            164. + 38. * (0.21 * t + 0.5).cos(),
            66. + 6. * (0.52 * t).sin(),
        ),
        scale: 1.02 + 0.04 * (0.36 * t).sin(),
        pitch: 0.04 + 0.06 * (0.54 * t).cos(),
        phase,
        vertical: false,
        facing: 1.,
    };
    let blue = [44, 101, 131];
    let shade = [14, 54, 82];
    // Far pectoral and two dorsal fins.
    p.shape(
        c,
        &[
            (-34., 9.),
            (-14., 14.),
            (-2., 30.),
            (20., 34.),
            (14., 23.),
            (5., 12.),
            (-8., 7.),
        ],
        shade,
        1.,
    );
    p.shape(
        c,
        &[
            (-31., -14.),
            (-17., -17.),
            (-7., -46.),
            (5., -47.),
            (1., -36.),
            (4., -19.),
            (14., -12.),
        ],
        blue,
        1.,
    );
    p.line(
        c,
        &[(-24., -17.), (-11., -28.), (-8., -43.), (5., -47.)],
        ICE,
        0.77,
    );
    p.shape(
        c,
        &[
            (47., -7.),
            (54., -10.),
            (56., -16.),
            (61., -16.),
            (59., -10.),
            (63., -7.),
            (69., -5.),
        ],
        blue,
        1.,
    );
    p.shape(
        c,
        &[
            (23., 10.),
            (34., 12.),
            (36., 21.),
            (50., 22.),
            (43., 14.),
            (45., 10.),
            (49., 7.),
        ],
        shade,
        1.,
    );
    // Crescent tail, upper lobe longer than lower.
    p.shape(
        c,
        &[
            (72., -3.),
            (89., -12.),
            (102., -45.),
            (121., -49.),
            (113., -38.),
            (105., -20.),
            (104., -17.),
            (105., -14.),
            (100., -8.),
            (98., -4.),
            (93., 5.),
            (112., 23.),
            (114., 33.),
            (98., 30.),
            (87., 13.),
            (72., 4.),
        ],
        blue,
        1.,
    );
    p.line(
        c,
        &[(73., -3.), (90., -13.), (103., -45.), (121., -49.)],
        ICE,
        0.7,
    );
    p.line(
        c,
        &[(89., 10.), (97., 20.), (102., 26.), (113., 32.)],
        ICE,
        0.48,
    );
    let back = [
        (-111., 0.),
        (-88., -10.),
        (-63., -23.),
        (-26., -21.),
        (13., -21.),
        (49., -8.),
        (83., -4.),
    ];
    p.shape(
        c,
        &[
            back[0],
            back[1],
            back[2],
            back[3],
            back[4],
            back[5],
            back[6],
            (88., -2.),
            (87., 1.),
            (83., 4.),
            (43., 7.),
            (4., 22.),
            (-40., 20.),
            (-61., 19.),
            (-89., 14.),
            (-97., 6.),
            (-104., 5.),
            (-113., 4.),
            (-111., 0.),
        ],
        blue,
        1.,
    );
    p.shape(
        c,
        &[
            (-109., 1.),
            (-87., -6.),
            (-64., -14.),
            (-31., -13.),
            (18., -15.),
            (43., -5.),
            (82., 0.),
            (44., -7.),
            (6., -20.),
            (-28., -20.),
            (-60., -22.),
            (-91., -9.),
            (-109., 1.),
        ],
        ICE,
        0.36,
    );
    p.shape(
        c,
        &[
            (-109., 3.),
            (-85., 4.),
            (-61., 0.),
            (-41., 3.),
            (12., 9.),
            (36., 0.),
            (82., 2.),
            (36., 8.),
            (7., 22.),
            (-40., 20.),
            (-64., 19.),
            (-87., 14.),
            (-97., 6.),
            (-103., 5.),
            (-107., 5.),
            (-109., 3.),
        ],
        [165, 203, 203],
        0.93,
    );
    p.line(c, &back, ICE, 0.85);
    p.line(
        c,
        &[(-90., -6.), (-42., -22.), (7., -15.), (40., -8.)],
        GLINT,
        0.33,
    );
    p.line(
        c,
        &[(-99., 6.), (-88., 6.), (-75., 11.), (-68., 6.)],
        INK,
        0.93,
    );
    p.line(
        c,
        &[(-94., 8.), (-86., 9.), (-73., 13.), (-69., 8.)],
        GLINT,
        0.74,
    );
    p.eye(c, (-84., -1.8), 2.9);
    p.dot(c, (-102., 1.), 1.3, INK, 0.9);
    for i in 0..5 {
        let x = -60. + i as f32 * 3.65;
        p.line(
            c,
            &[
                (x, -5.),
                (x - 2.4, 0.),
                (x - 1.7, 5.),
                (x + 0.3, 9.8 - i as f32 * 0.66),
            ],
            shade,
            0.9,
        );
    }
    let fin = 49. + 3.7 * (phase * 0.5).sin();
    p.shape(
        c,
        &[
            (-42., 6.),
            (-27., 5.),
            (-17., 7.),
            (-12., 14.),
            (-7., 25.),
            (4., fin - 4.),
            (16., fin),
            (-7., fin + 2.),
            (-33., 25.),
            (-42., 6.),
        ],
        shade,
        1.,
    );
    p.shape(
        c,
        &[
            (-41., 6.),
            (-18., 6.),
            (-18., 20.),
            (0., fin - 6.),
            (-18., fin - 12.),
            (-35., 20.),
            (-41., 6.),
        ],
        blue,
        0.9,
    );
    p.line(
        c,
        &[(-41., 7.), (-36., 20.), (-10., fin), (16., fin)],
        ICE,
        0.6,
    );
    for i in 0..8 {
        let x = -35. + 11. * i as f32;
        p.line(
            c,
            &[
                (x, -10. + 0.055 * x),
                (x + 4., -8.),
                (x + 5., -6.),
                (x + 6., -4.),
            ],
            ICE,
            0.12 + 0.07 * (i as f32 + t).cos(),
        );
    }
}

pub(super) fn whale(c: &mut Canvas, t: f32) {
    shoal(c, t, 24.);
    for (x, y, scale, lag) in [(107., 110., 0.41, 1.7), (157., 66., 1.04, 0.)] {
        let phase = t * 1.25 + lag;
        let p = Pose {
            at: (
                x + 24. * (0.26 * t + lag).cos(),
                y + 5. * (phase - 0.5).sin(),
            ),
            scale,
            pitch: 0.10 + 0.083 * (phase + 0.6).sin(),
            phase,
            vertical: true,
            facing: 1.,
        };
        let back = [
            (-109., -5.),
            (-108., -20.),
            (-77., -24.),
            (-54., -25.),
            (-8., -29.),
            (23., -10.),
            (50., -9.),
            (65., -9.),
            (80., -4.),
            (95., -4.),
        ];
        let blue = [30, 76, 103];
        let gray = [113, 163, 178];
        let dark = [10, 37, 60];
        let reach = 41. + 8. * (phase - 0.6).sin();
        // Wing-like flukes turn with the tailstock.
        let lift = 13. + 7. * (phase - 3.).cos();
        p.shape(
            c,
            &[
                (86., 0.),
                (98., -13.),
                (118., -lift),
                (131., -lift - 1.),
                (127., -lift + 5.),
                (112., -4.),
                (106., 0.),
                (118., 6.),
                (125., lift - 1.),
                (124., lift + 5.),
                (112., lift + 2.),
                (90., 10.),
                (86., 0.),
            ],
            blue,
            1.,
        );
        p.line(
            c,
            &[(87., -1.), (97., -12.), (121., -lift), (131., -lift - 1.)],
            ICE,
            0.79,
        );
        p.line(
            c,
            &[(104., 1.), (113., 7.), (123., lift - 1.), (124., lift + 5.)],
            gray,
            0.9,
        );
        p.shape(
            c,
            &[
                (23., -11.),
                (37., -12.),
                (39., -18.),
                (45., -16.),
                (43., -13.),
                (44., -10.),
                (55., -8.),
            ],
            blue,
            1.,
        );
        p.shape(
            c,
            &[
                (-40., 8.),
                (-14., 15.),
                (13., reach),
                (43., reach - 1.),
                (34., 20.),
                (4., 9.),
                (-16., 4.),
            ],
            gray,
            0.74,
        );
        p.shape(
            c,
            &[
                back[0],
                back[1],
                back[2],
                back[3],
                back[4],
                back[5],
                back[6],
                back[7],
                back[8],
                back[9],
                (99., -1.),
                (99., 3.),
                (95., 4.),
                (24., 6.),
                (18., 31.),
                (-44., 27.),
                (-78., 25.),
                (-109., 14.),
                (-109., -5.),
            ],
            blue,
            1.,
        );
        p.shape(
            c,
            &[
                (-109., -5.),
                (-82., -13.),
                (-61., 5.),
                (-40., 6.),
                (-13., 12.),
                (36., 4.),
                (92., 2.),
                (30., 7.),
                (14., 30.),
                (-44., 27.),
                (-78., 25.),
                (-109., 14.),
                (-109., -5.),
            ],
            gray,
            1.,
        );
        p.shape(
            c,
            &[
                (-105., -11.),
                (-66., -21.),
                (-57., -18.),
                (-32., -17.),
                (1., -15.),
                (27., -7.),
                (56., -7.),
                (22., -10.),
                (-8., -26.),
                (-54., -24.),
                (-74., -25.),
                (-99., -20.),
                (-105., -11.),
            ],
            ICE,
            0.21,
        );
        p.line(c, &back, ICE, 0.81);
        p.line(
            c,
            &[(-107., -6.), (-74., -16.), (-66., 6.), (-44., 5.)],
            dark,
            0.98,
        );
        p.line(
            c,
            &[(-109., -4.), (-95., 14.), (-78., 29.), (-36., 26.)],
            ICE,
            0.6,
        );
        // Throat pleats fan out from the lower lip.
        for i in 0..7 {
            let d = i as f32;
            p.line(
                c,
                &[
                    (-106. + 2.3 * d, -2. - 0.77 * d),
                    (-96. + d * 5., 17. - d * 2.8),
                    (-71., 25. - d * 2.2),
                    (-34., 26. - d * 2.8),
                ],
                dark,
                0.58,
            );
        }
        for i in 0..38 {
            let k = i as f32;
            let x = -98. + (k * 11.31) % 86.;
            let y = -12. - (k * 3.18).cos() * 4. - (k * 1.6).sin() * 2.;
            p.dot(c, (x, y), 1.45 + 0.45 * (k * 10.).cos(), ICE, 0.33);
        }
        p.eye(c, (-55., 2.), 2.55);
        let tip = reach + 7.;
        p.shape(
            c,
            &[
                (-37., 7.),
                (-1., 9.),
                (20., tip - 13.),
                (45., tip - 1.),
                (36., tip + 6.),
                (12., tip + 3.),
                (-1., tip - 5.),
                (-17., tip - 14.),
                (-27., 24.),
                (-37., 7.),
            ],
            dark,
            1.,
        );
        p.shape(
            c,
            &[
                (-36., 9.),
                (-12., 21.),
                (3., tip - 3.),
                (44., tip),
                (22., tip + 9.),
                (-16., tip - 3.),
                (-36., 9.),
            ],
            ICE,
            0.94,
        );
        p.line(
            c,
            &[(-34., 8.), (0., 10.), (17., tip - 12.), (45., tip - 1.)],
            gray,
            0.8,
        );
        for i in 0..10 {
            let f = i as f32 / 10.;
            p.dot(
                c,
                (-33. + 64. * f, 11. + (tip - 11.) * (1. - (1. - f).powi(2))),
                1.7,
                GLINT,
                0.8,
            );
        }
    }
}

fn anemone(c: &mut Canvas, t: f32, near: bool) {
    for i in 0..if near { 42 } else { 68 } {
        let id = i as f32;
        let x = (id * 71.38).rem_euclid(342.) - 9.;
        let length = (if near { 14. } else { 29. })
            + 8. * (id * 3.73).sin()
            + 23. * (x * 0.021 + 0.4).cos().powi(4);
        let phase = t * 0.89 + x * 0.03 + 0.64 * (id * 8.1).sin();
        let tip = (
            x + 7. * phase.sin() + 6. * (id * 0.67).cos(),
            147. - length + 2. * phase.cos(),
        );
        let path = bezier(&[
            (x, 148.),
            (x + 2., 138.),
            (tip.0 - 10. * (phase - 0.6).sin(), tip.1 + 14.),
            tip,
        ]);
        let (body, top) = if near {
            ([24, 95, 106], [120, 224, 181])
        } else {
            ([18, 62, 88], [76, 142, 158])
        };
        for (n, &(u, v)) in path.iter().enumerate() {
            let weight = n as f32 * 0.1;
            c.glow((u, v), 6.8 - 2.2 * weight, INK, 0.96);
            c.glow((u, v), 5.6 - 1.9 * weight, body, 0.95);
            c.glow((u - 1., v), 2.4, top, 0.32);
        }
        c.glow(tip, 4.3, top, 0.96);
        c.glow((tip.0 - 0.4, tip.1 - 0.9), 1.95, GLINT, 0.7);
    }
}

pub(super) fn clownfish(c: &mut Canvas, t: f32) {
    c.glow((92., 43.), 93., [33, 129, 133], 0.31);
    anemone(c, t, false);
    for (x, y, scale, dir, offset) in [(89., 80., 0.33, -1., 0.), (206., 57., 0.68, 1., 2.3)] {
        let w = 0.67 * t + offset;
        let phase = t * 5.1 + offset;
        let p = Pose {
            at: (x + 21. * w.sin(), y + 8. * (w * 1.27).cos()),
            scale,
            pitch: 0.10 * w.sin() + 0.05 * phase.cos(),
            phase,
            vertical: false,
            facing: dir,
        };
        let amber = [253, 127, 41];
        let rust = [169, 53, 32];
        let cream = [255, 237, 189];
        let shadow = [255, 180, 69];
        let coal = [18, 30, 42];
        let fin = |c: &mut Canvas, a: &[Point], b: &[Point]| {
            p.shape(c, a, coal, 1.);
            p.shape(c, b, amber, 1.);
        };
        // Fan tail, dorsal sail, anal and pelvic fins, each with a dark margin.
        fin(
            c,
            &[
                (53., -10.),
                (78., -13.),
                (106., -43.),
                (118., -29.),
                (129., -12.),
                (129., 22.),
                (113., 29.),
                (95., 36.),
                (76., 15.),
                (53., 9.),
            ],
            &[
                (59., -7.),
                (81., -14.),
                (102., -31.),
                (111., -24.),
                (119., -11.),
                (119., 16.),
                (110., 23.),
                (96., 30.),
                (77., 10.),
                (59., 7.),
            ],
        );
        for j in -3..=3 {
            let y = j as f32 * 6.;
            p.line(
                c,
                &[(65., 0.), (84., y * 0.38), (99., y * 0.91), (113., y)],
                cream,
                0.42,
            );
        }
        fin(
            c,
            &[
                (-64., -24.),
                (-48., -56.),
                (-17., -58.),
                (-5., -49.),
                (18., -51.),
                (50., -49.),
                (54., -13.),
            ],
            &[
                (-60., -26.),
                (-39., -53.),
                (-20., -51.),
                (-5., -44.),
                (19., -46.),
                (43., -41.),
                (49., -12.),
            ],
        );
        fin(
            c,
            &[(-45., 26.), (-46., 55.), (-21., 63.), (-10., 35.)],
            &[(-40., 32.), (-39., 49.), (-26., 56.), (-14., 35.)],
        );
        fin(
            c,
            &[(7., 30.), (29., 56.), (56., 35.), (64., 9.)],
            &[(13., 30.), (29., 48.), (51., 33.), (56., 13.)],
        );
        for j in 0..11 {
            let x = -45. + 8. * j as f32;
            p.line(
                c,
                &[
                    (x, -29.),
                    (x + 2., -32.),
                    (x + 3., -37.),
                    (x + 4., -42. + 0.07 * x),
                ],
                cream,
                0.4,
            );
        }
        let outline = [
            (-94., 3.),
            (-75., -34.),
            (-47., -44.),
            (-10., -40.),
            (20., -38.),
            (39., -18.),
            (67., -12.),
            (77., -6.),
            (77., 6.),
            (67., 12.),
            (37., 16.),
            (20., 42.),
            (-24., 40.),
            (-54., 38.),
            (-80., 27.),
            (-94., 7.),
            (-95., 6.),
            (-95., 5.),
            (-94., 3.),
        ];
        p.shape(c, &outline, amber, 1.);
        p.shape(
            c,
            &[
                (-93., 7.),
                (-65., 27.),
                (-4., 34.),
                (66., 11.),
                (42., 15.),
                (17., 42.),
                (-24., 40.),
                (-54., 38.),
                (-80., 27.),
                (-93., 7.),
            ],
            rust,
            0.6,
        );
        p.shape(
            c,
            &[
                (-84., -8.),
                (-69., -29.),
                (-40., -42.),
                (-13., -39.),
                (8., -37.),
                (25., -28.),
                (38., -21.),
                (-15., -35.),
                (-47., -26.),
                (-84., -8.),
            ],
            shadow,
            0.91,
        );
        // Three irregular saddle bands with a fine near-black outer edge.
        for (x, top, bottom, width, bend) in [
            (-52., -34., 34., 9., 14.),
            (1., -38., 36., 12., -13.),
            (55., -15., 15., 6., -4.),
        ] {
            for (d, color) in [(width + 3.7, coal), (width, cream)] {
                let l = x - d;
                let r = x + d;
                p.shape(
                    c,
                    &[
                        (l, top + 2.),
                        (l + bend, -15.),
                        (l + bend * 0.54, 15.),
                        (l, bottom - 2.),
                        (l + 4., bottom),
                        (r - 4., bottom + 1.),
                        (r, bottom),
                        (r + bend * 0.82, 13.),
                        (r + bend, -13.),
                        (r, top),
                        (r - 4., top - 1.),
                        (l + 4., top),
                        (l, top + 2.),
                    ],
                    color,
                    1.,
                );
            }
        }
        p.line(c, &outline, INK, 0.8);
        p.line(
            c,
            &[(-89., -3.), (-72., -31.), (-38., -44.), (-9., -39.)],
            cream,
            0.91,
        );
        p.line(
            c,
            &[(-94., 6.), (-88., 8.), (-83., 9.), (-78., 6.)],
            INK,
            1.,
        );
        p.dot(c, (-69., -5.), 12., shadow, 1.);
        p.eye(c, (-69., -5.), 8.);
        let flutter = 7. * (phase * 0.78).sin();
        fin(
            c,
            &[
                (-34., 1.),
                (-18., -6.),
                (7., 1.),
                (9., 15. + flutter),
                (5., 36. + flutter),
                (-23., 29.),
                (-34., 1.),
            ],
            &[
                (-32., 2.),
                (-18., -3.),
                (2., 3.),
                (4., 15. + flutter),
                (0., 29. + flutter),
                (-23., 24.),
                (-32., 2.),
            ],
        );
        for j in 1..5 {
            let f = j as f32 / 5.;
            p.line(
                c,
                &[
                    (-32., 2.),
                    (-24., 6.),
                    (-12., f * 20.),
                    (1. - f * 6., f * 19. + 4. + flutter),
                ],
                cream,
                0.38,
            );
        }
    }
    anemone(c, t, true);
    for i in 0..13 {
        let f = i as f32;
        let y = (f * 35. - t * (3. + (f * 1.89).cos())).rem_euclid(157.) - 5.;
        let x = 40. + (5.7 * f).cos() * 25. + 4. * (t * 0.78 + f).sin();
        let r = 1.4 + 1.1 * (f * 1.33).sin();
        for j in 0..15 {
            let a = j as f32 * TAU / 15.;
            c.glow((x + r * a.cos(), y + 0.75 * r * a.sin()), 0.98, ICE, 0.33);
        }
        c.glow((x - 0.3 * r, y - 0.65 * r), 1.26, GLINT, 0.8);
    }
}
