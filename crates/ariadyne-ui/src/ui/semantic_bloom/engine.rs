/*
 * Adapted from ThreeUI Semantic Bloom, https://github.com/MengTo/threeui
 * MIT License — Copyright (c) 2026 Meng To
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */
use std::f64::consts::PI;

/// A word center or pointer in host-local CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloomPoint {
    /// Horizontal position.
    pub x: f64,
    /// Vertical position.
    pub y: f64,
}

/// One moving disc, with a persistent size factor and palette index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloomParticle {
    /// Horizontal position.
    pub x: f64,
    /// Vertical position.
    pub y: f64,
    /// Horizontal velocity per step.
    pub vx: f64,
    /// Vertical velocity per step.
    pub vy: f64,
    /// Current radius in CSS pixels.
    pub radius: f64,
    /// Multiplier retained across configuration changes.
    pub radius_factor: f64,
    /// Direction of wander in radians.
    pub angle: f64,
    /// Palette index from zero to three.
    pub color: usize,
}

impl BloomParticle {
    pub(super) fn distance(&self, point: BloomPoint) -> f64 {
        (point.x - self.x).hypot(point.y - self.y)
    }
}

/// Clamp a finite input or substitute the supplied default.
pub fn bloom_number(value: f64, fallback: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}
/// Simulation parameters. Use struct update syntax with `..Default::default()` for omitted fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloomOptions {
    /// Number of particles, 8–100. Default 50.
    pub particle_count: f64,
    /// Particle radius in CSS pixels, 6–28. Default 15.
    pub radius: f64,
    /// Playback speed, 0–2. Zero freezes the simulation.
    pub speed: f64,
    /// Organic wandering force, 0–1. Default 0.5.
    pub wander: f64,
    /// Velocity retained per 60Hz step, 0.8–0.98. Default 0.95.
    pub damping: f64,
    /// Pointer force multiplier, 0–3. Default 1.
    pub pointer_attraction: f64,
    /// Pointer attraction reach in CSS pixels, 0–600. Default 400.
    pub pointer_radius: f64,
    /// Text force multiplier, 0–3. Default 1.
    pub text_attraction: f64,
    /// Text attraction reach in CSS pixels, 0–400. Default 200.
    pub text_radius: f64,
    /// Maximum distance for connections, 0–240 CSS pixels. Default 150.
    pub connection_distance: f64,
}
impl Default for BloomOptions {
    fn default() -> Self {
        Self {
            particle_count: 50.0,
            radius: 15.0,
            speed: 1.0,
            wander: 0.5,
            damping: 0.95,
            pointer_attraction: 1.0,
            pointer_radius: 400.0,
            text_attraction: 1.0,
            text_radius: 200.0,
            connection_distance: 150.0,
        }
    }
}
/// Bound physics inputs and round the population to whole particles.
pub fn normalize_bloom_options(o: BloomOptions) -> BloomOptions {
    let d = BloomOptions::default();
    BloomOptions {
        particle_count: bloom_number(o.particle_count, d.particle_count, 8.0, 100.0).round(),
        radius: bloom_number(o.radius, d.radius, 6.0, 28.0),
        speed: bloom_number(o.speed, d.speed, 0.0, 2.0),
        wander: bloom_number(o.wander, d.wander, 0.0, 1.0),
        damping: bloom_number(o.damping, d.damping, 0.8, 0.98),
        pointer_attraction: bloom_number(o.pointer_attraction, d.pointer_attraction, 0.0, 3.0),
        pointer_radius: bloom_number(o.pointer_radius, d.pointer_radius, 0.0, 600.0),
        text_attraction: bloom_number(o.text_attraction, d.text_attraction, 0.0, 3.0),
        text_radius: bloom_number(o.text_radius, d.text_radius, 0.0, 400.0),
        connection_distance: bloom_number(o.connection_distance, d.connection_distance, 0.0, 240.0),
    }
}

fn random(state: &mut u32) -> f64 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*state) / 4_294_967_296.0
}

/// Seeded simulation with a fixed 60 Hz timestep.
pub struct BloomSimulation {
    pub(super) width: f64,
    pub(super) height: f64,
    particles: Vec<BloomParticle>,
    options: BloomOptions,
    state: u32,
    accumulator: f64,
    gathering: u16,
}

impl BloomSimulation {
    /// Create a centered population using the given 32-bit seed.
    pub fn new(width: f64, height: f64, options: BloomOptions, seed: u32) -> Self {
        let mut sim = Self {
            width,
            height,
            options,
            particles: Vec::new(),
            state: seed,
            accumulator: 0.,
            gathering: 0,
        };
        sim.configure(options);
        sim
    }
    /// Current particle positions in drawing order.
    pub fn particles(&self) -> &[BloomParticle] {
        &self.particles
    }
    /// Effective, bounded physics settings.
    pub fn options(&self) -> BloomOptions {
        self.options
    }
    /// Retain existing particles when changing density or forces.
    pub fn configure(&mut self, options: BloomOptions) {
        let o = normalize_bloom_options(options);
        self.options = o;
        let count = o.particle_count as usize;
        self.particles.truncate(count);
        while self.particles.len() < count {
            let radius_factor = 0.8 + random(&mut self.state) * 0.5;
            self.particles.push(BloomParticle {
                x: self.width / 2. + (random(&mut self.state) - 0.5) * self.width.min(100.),
                y: self.height / 2. + (random(&mut self.state) - 0.5) * self.height.min(100.),
                vx: (random(&mut self.state) - 0.5) * 2.,
                vy: (random(&mut self.state) - 0.5) * 2.,
                radius: o.radius * radius_factor,
                radius_factor,
                angle: random(&mut self.state) * PI * 2.,
                color: self.particles.len() % 4,
            });
        }
        for p in &mut self.particles {
            p.radius = o.radius * p.radius_factor;
        }
    }
    /// Scale positions proportionally to a new host size.
    pub fn resize(&mut self, width: f64, height: f64) {
        for p in &mut self.particles {
            p.x = p.x / self.width.max(1.) * width;
            p.y = p.y / self.height.max(1.) * height;
        }
        self.width = width;
        self.height = height;
    }
    /// Pull particles toward words for the next 240 steps.
    pub fn gather(&mut self) {
        self.gathering = 240;
    }
    /// Resolve a direct command even while playback is frozen.
    pub fn settle(&mut self, words: &[BloomPoint]) {
        for _ in 0..180 {
            self.step(words, None);
        }
        self.accumulator = 0.;
    }
    /// Spread particles around the center with outward velocity.
    pub fn scatter(&mut self) {
        self.gathering = 0;
        for p in &mut self.particles {
            let angle = random(&mut self.state) * PI * 2.;
            let distance = 0.2 + random(&mut self.state) * 0.24;
            p.x = self.width / 2. + angle.cos() * self.width * distance;
            p.y = self.height / 2. + angle.sin() * self.height * distance;
            p.vx = angle.cos() * 4.;
            p.vy = angle.sin() * 4.;
        }
    }
    /// Consume elapsed seconds and return the number of steps, capped at four.
    pub fn advance(
        &mut self,
        seconds: f64,
        words: &[BloomPoint],
        pointer: Option<BloomPoint>,
    ) -> usize {
        if self.options.speed == 0. || !seconds.is_finite() || seconds <= 0. {
            return 0;
        }
        self.accumulator += (seconds * self.options.speed).min(1. / 15.);
        let mut steps = 0;
        while self.accumulator + 1e-10 >= 1. / 60. && steps < 4 {
            self.step(words, pointer);
            self.accumulator = (self.accumulator - 1. / 60.).max(0.);
            steps += 1;
        }
        steps
    }
    fn step(&mut self, words: &[BloomPoint], pointer: Option<BloomPoint>) {
        let o = self.options;
        let gathering = self.gathering > 0;
        for p in &mut self.particles {
            p.angle += (random(&mut self.state) - 0.5) * 0.2;
            p.vx = (p.vx + p.angle.cos() * o.wander) * o.damping;
            p.vy = (p.vy + p.angle.sin() * o.wander) * o.damping;
            if let Some(q) = pointer
                && p.distance(q) < o.pointer_radius
            {
                p.vx += (q.x - p.x) * 0.002 * o.pointer_attraction;
                p.vy += (q.y - p.y) * 0.002 * o.pointer_attraction;
            }
            let mut nearest = BloomPoint {
                x: self.width / 2.,
                y: self.height / 2.,
            };
            let mut distance = f64::INFINITY;
            for &word in words {
                let d = p.distance(word);
                if d < distance {
                    distance = d;
                    nearest = word;
                }
            }
            if gathering || distance < o.text_radius {
                let force = if gathering {
                    0.01
                } else {
                    0.01 * o.text_attraction
                };
                p.vx += (nearest.x - p.x) * force;
                p.vy += (nearest.y - p.y) * force;
            }
            p.x = wrap(p.x + p.vx, self.width);
            p.y = wrap(p.y + p.vy, self.height);
        }
        self.gathering = self.gathering.saturating_sub(1);
    }
}

fn wrap(value: f64, limit: f64) -> f64 {
    if value < 0. {
        limit
    } else if value > limit {
        0.
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CENTER: BloomPoint = BloomPoint { x: 400., y: 300. };
    const STEP: f64 = 1. / 60.;

    #[test]
    fn invalid_inputs_stay_finite_and_bounded() {
        let o = normalize_bloom_options(BloomOptions {
            particle_count: f64::INFINITY,
            radius: -1.,
            speed: f64::NAN,
            connection_distance: 99999.,
            ..Default::default()
        });
        assert_eq!(o.particle_count, 50.);
        assert_eq!(o.radius, 6.);
        assert_eq!(o.speed, 1.);
        assert_eq!(o.connection_distance, 240.);
    }

    #[test]
    fn same_seed_matches_at_30_and_120_hz() {
        let mut slow = BloomSimulation::new(600., 400., Default::default(), 17);
        let mut fast = BloomSimulation::new(600., 400., Default::default(), 17);
        for _ in 0..60 {
            slow.advance(1. / 30., &[], None);
        }
        for _ in 0..240 {
            fast.advance(1. / 120., &[], None);
        }
        assert_eq!(slow.particles, fast.particles);
    }

    #[test]
    fn pointer_attraction_moves_center() {
        let options = BloomOptions {
            wander: 0.,
            ..Default::default()
        };
        let mut attracted = BloomSimulation::new(800., 600., options, 9);
        let mut resting = BloomSimulation::new(800., 600., options, 9);
        for _ in 0..30 {
            attracted.advance(STEP, &[], Some(BloomPoint { x: 600., y: 300. }));
            resting.advance(STEP, &[], None);
        }
        let center = |s: &BloomSimulation| {
            s.particles.iter().map(|p| p.x).sum::<f64>() / s.particles.len() as f64
        };
        assert!(center(&attracted) > center(&resting) + 80.);
    }

    #[test]
    fn zero_speed_freezes_and_background_gaps_are_bounded() {
        let mut s = BloomSimulation::new(
            600.,
            400.,
            BloomOptions {
                speed: 0.,
                ..Default::default()
            },
            8,
        );
        let before = s.particles.clone();
        s.advance(100., &[], Some(BloomPoint { x: 100., y: 100. }));
        assert_eq!(s.particles, before);
        s.configure(BloomOptions {
            speed: 1.,
            ..Default::default()
        });
        assert!(s.advance(100., &[], None) <= 4);
    }

    #[test]
    fn resizing_and_population_changes_keep_particles_in_bounds() {
        let mut s = BloomSimulation::new(800., 600., Default::default(), 4);
        s.resize(280., 180.);
        s.configure(BloomOptions {
            particle_count: 80.,
            ..Default::default()
        });
        assert_eq!(s.particles.len(), 80);
        for _ in 0..600 {
            s.advance(STEP, &[BloomPoint { x: 140., y: 90. }], None);
        }
        assert!(s.particles.iter().all(|p| p.x.is_finite()
            && p.y.is_finite()
            && (0.0..=280.).contains(&p.x)
            && (0.0..=180.).contains(&p.y)));
    }

    #[test]
    fn gather_joins_scattered_particles_around_text() {
        let mut s = BloomSimulation::new(
            800.,
            600.,
            BloomOptions {
                wander: 0.,
                ..Default::default()
            },
            5,
        );
        s.scatter();
        let distance =
            |s: &BloomSimulation| s.particles.iter().map(|p| p.distance(CENTER)).sum::<f64>();
        let before = distance(&s);
        s.gather();
        for _ in 0..180 {
            s.advance(STEP, &[CENTER], None);
        }
        assert!(distance(&s) < before * 0.35);
    }

    #[test]
    fn gather_settles_immediately_at_zero_speed() {
        let mut s = BloomSimulation::new(
            800.,
            600.,
            BloomOptions {
                speed: 0.,
                wander: 0.,
                ..Default::default()
            },
            7,
        );
        s.scatter();
        s.gather();
        s.settle(&[CENTER]);
        assert_eq!(s.options.speed, 0.);
        assert!(s.particles.iter().all(|p| p.distance(CENTER) < 20.));
    }
}
