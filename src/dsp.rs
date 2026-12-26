pub struct Engine {
    rate: f32,
    power: f32,
    fast: f32,
    peak: f32,
    out: f32,
    gain: f32,
    voiced: u32,
    reopening: bool,
}
fn db(power: f32) -> f32 {
    10. * power.max(1e-9).log10()
}
impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            power: 0.,
            fast: 0.,
            peak: 0.,
            out: 0.,
            gain: 1.,
            voiced: 0,
            reopening: false,
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.rate);
    }
    pub fn process(
        &mut self,
        b: &mut [&mut [f32]],
        [a, z, lift, cut, speed]: [f32; 5],
    ) -> [f32; 3] {
        let (lo, hi) = (a.min(z), a.max(z));
        let coeff = |ms: f32| 1. - (-1000. / (ms * self.rate)).exp();
        let rms = coeff(40.);
        let quick = coeff(6.);
        // Response is the settling time, approximately four time constants.
        let up = coeff(speed * 0.25);
        let open = coeff(1.5);
        let close = coeff(55.);
        let release_lift = coeff(10.);
        let down = coeff(speed * 0.28);
        let peak_decay = 1. - coeff(18.);
        let attack = coeff(0.6);
        let threshold = 10f32.powf(hi / 20.);
        let min_gain = 10f32.powf(-cut / 20.);
        for i in 0..b[0].len() {
            // Link stereo by the louder channel to avoid moving the stereo image.
            let power = b.iter().map(|c| c[i] * c[i]).fold(0f32, f32::max);
            self.power += (power - self.power) * rms;
            self.fast += (power - self.fast) * quick;
            // Hold sudden peaks long enough to cancel a previous lift without
            // repeatedly switching gain within a waveform cycle.
            self.peak = power.max(self.peak * peak_decay);
            let level = db(self.power);
            let recent = db(self.fast);
            // Open promptly on syllables, close on the slower RMS envelope.
            let detected = level.max(recent - 3.);
            // Allow short dips between vocal cycles without restarting the onset timer.
            let active = recent > lo || (self.voiced > 0 && recent > lo - 2. && level >= lo);
            self.voiced = if active {
                self.voiced.saturating_add(1)
            } else {
                0
            };
            let activity = ((detected - lo) / 0.9).clamp(0., 1.)
                * ((self.voiced as f32 / self.rate - 0.012) / 0.008).clamp(0., 1.);
            let loud = level.max(recent - 1.);
            let amount = if detected < lo {
                -((lo - detected) * 3.).min(18.)
            } else if loud > hi {
                -(loud - hi).min(cut)
            } else {
                (hi - detected).max(0.).min(lift) * activity
            };
            let ceiling =
                (threshold * std::f32::consts::SQRT_2 / self.peak.max(1e-12).sqrt()).max(min_gain);
            let target = 10f32.powf(amount / 20.).min(ceiling);
            if detected < lo {
                self.reopening = true;
            } else if self.gain >= 0.999 || target <= self.gain {
                self.reopening = false;
            }
            let k = if target < self.gain && (loud > hi || ceiling < self.gain) {
                attack
            } else if recent < lo && self.gain > 1. && target < self.gain {
                release_lift
            } else if detected < lo {
                close
            } else if self.reopening {
                open
            } else if target < self.gain {
                down
            } else {
                up
            };
            let target = if self.reopening {
                target.min(1.)
            } else {
                target
            };
            // Cancel stale boost on the first loud sample, even before RMS rises.
            self.gain = self.gain.min(ceiling.max(1.));
            let applied_gain = self.gain;
            self.gain += (target - self.gain) * k;
            let applied = applied_gain;
            for c in b.iter_mut() {
                c[i] *= applied;
            }
            self.out += (power * applied * applied - self.out) * rms;
        }
        for v in [
            &mut self.power,
            &mut self.out,
            &mut self.fast,
            &mut self.peak,
        ] {
            if *v < 1e-20 {
                *v = 0.;
            }
        }
        [db(self.power), db(self.out), db(self.gain.powi(2))]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const DEFAULT: [f32; 5] = [-50., -16., 9., 12., 180.];
    #[test]
    fn levels() {
        for (input, want) in [
            (-70., -18.),
            (-44., 9.),
            (-25., 9.),
            (-18., 2.),
            (-11., -5.),
            (0., -12.),
        ] {
            let mut e = Engine::new(48000.);
            let mut x = vec![10f32.powf(input / 20.); 96000];
            let m = e.process(&mut [&mut x], DEFAULT);
            assert!((m[2] - want).abs() < 0.05, "{m:?}");
            assert!((m[1] - input - want).abs() < 0.06);
        }
    }
    #[test]
    fn stereo_reset_and_silence() {
        let mut e = Engine::new(44100.);
        let mut a = vec![0.4; 44100];
        let mut b = vec![-0.2; 44100];
        e.process(&mut [&mut a, &mut b], DEFAULT);
        assert_eq!(a[0], 0.4);
        assert!(a.iter().zip(&b).all(|(x, y)| *x == -2. * y));
        e.reset();
        a.fill(0.);
        let m = e.process(&mut [&mut a], DEFAULT);
        assert_eq!(m[..2], [-90., -90.]);
        assert!(a.iter().all(|v| *v == 0.));
    }
    #[test]
    fn changing_thresholds() {
        let mut e = Engine::new(96000.);
        let mut x = vec![0.1; 192000];
        let mut p = DEFAULT;
        p[0] = -45.;
        p[1] = -8.;
        p[2] = 3.;
        let m = e.process(&mut [&mut x], p);
        assert!((m[2] - 3.).abs() < 0.05);
        x.fill(0.1);
        p[0] = -42.;
        p[1] = -32.;
        p[3] = 6.;
        let m = e.process(&mut [&mut x], p);
        assert!((m[2] + 6.).abs() < 0.05);
    }
}
#[test]
fn pause_to_voice() {
    let mut e = Engine::new(48000.);
    let mut noise = vec![0.0001; 48000];
    let settings = [-50., -16., 9., 12., 180.];
    e.process(&mut [&mut noise], settings);
    let mut a = vec![0.55; 48000];
    let m = e.process(&mut [&mut a], settings);
    assert!(a.iter().all(|x| *x <= 0.55));
    assert!(m[2] < -7.);
}

#[test]
fn phrase_levels() {
    let mut e = Engine::new(48000.);
    let settings = crate::Parameters::default().values().map(|p| p.value());
    for (level, want) in [(-29., 10.), (-21., 2.), (-14., -5.)] {
        let mut x: Vec<_> = (0..72000)
            .map(|i| {
                (std::f32::consts::TAU * 200. * i as f32 / 48000.).sin()
                    * std::f32::consts::SQRT_2
                    * 10f32.powf(level / 20.)
            })
            .collect();
        let source = x.clone();
        for block in x.chunks_mut(257) {
            e.process(&mut [block], settings);
        }
        let rms =
            |s: &[f32]| 10. * (s[48000..].iter().map(|v| v * v).sum::<f32>() / 24000.).log10();
        let delta = rms(&x) - rms(&source);
        assert!((delta - want).abs() < 0.15);
    }
}

#[test]
fn blue_marker_controls_reduction() {
    let mut e = Engine::new(48000.);
    for (marker, expected) in [(-52., 0.), (-48., -6.), (-42., -18.)] {
        let mut x = vec![10f32.powf(-50. / 20.); 96000];
        let m = e.process(&mut [&mut x], [marker, -19., 0., 12., 180.]);
        eprintln!("marker {marker}, meters {m:?}");
        assert!((m[1] + 50. - expected).abs() < 0.1);
    }
}
#[test]
fn first_syllable() {
    let mut e = Engine::new(48000.);
    let params = [-45., -19., 9., 12., 180.];
    let mut a = vec![0.; 48000];
    e.process(&mut [&mut a], params);
    a.fill(0.08);
    e.process(&mut [&mut a], params);
    assert!(a[480] > 0.079);
}
#[test]
fn loud_after_quiet() {
    for ms in [20, 100, 1000] {
        let mut e = Engine::new(48000.);
        let settings = [-45., -19., 24., 12., 180.];
        let tone = |db: f32, n: usize| {
            (0..n * 48)
                .map(|i| {
                    (std::f32::consts::TAU * 200. * i as f32 / 48000.).sin()
                        * std::f32::consts::SQRT_2
                        * 10f32.powf(db / 20.)
                })
                .collect::<Vec<_>>()
        };
        let mut quiet = tone(-35., 1000);
        e.process(&mut [&mut quiet], settings);
        let mut loud = tone(-7., ms);
        let m = e.process(&mut [&mut loud], settings);
        let out = db(loud.iter().map(|s| s * s).sum::<f32>() / loud.len() as f32);
        assert!(out < -17. && out >= -19.1, "{ms} ms: {out}");
        assert!((m[2] + 12.).abs() < 0.1);
        assert!(loud.iter().all(|v| v.abs() < 0.65));
    }
}
#[test]
fn just_above_blue() {
    let settings = crate::Parameters::default().values().map(|p| p.value());
    for input in [-46., -44., -42., -39.] {
        let mut e = Engine::new(48000.);
        let mut tone: Vec<f32> = (0..48000)
            .map(|i| {
                (std::f32::consts::TAU * 160. * i as f32 / 48000.).sin()
                    * std::f32::consts::SQRT_2
                    * 10f32.powf(input / 20.)
            })
            .collect();
        let m = e.process(&mut [&mut tone], settings);
        let early = db(tone[4800..9600].iter().map(|s| s * s).sum::<f32>() / 4800.);
        let expected = if input < -45. {
            -49.
        } else {
            (input + 24.).min(-19.)
        };
        assert!((m[1] - expected).abs() < 0.15);
        if input > -45. {
            assert!(early > -26.);
            let mut background = vec![0.001; 4800];
            e.process(&mut [&mut background], settings);
            assert!(background[4799] < 0.0011);
        }
    }
}
