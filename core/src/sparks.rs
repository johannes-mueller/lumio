use crate::button::ButtonState;
use crate::{
    conf::*,
    interface::Interface,
    led::{self, Color},
    ledstrip::LEDStrip,
    player::{Show, StepResult},
};

const ISTRIP_LENGTH: isize = STRIP_LENGTH as isize;
pub const SPARK_NUM: usize = STRIP_NUM * SPARKS_PER_STRIP;

const ACCEL: isize = 24;

#[derive(Clone, Copy)]
pub struct MonoSpark {
    engine: SparkEngine,
    hue: f32,
    decay: u8,
    current_brightness: u8,
}

impl MonoSpark {
    pub fn new(strip: usize) -> MonoSpark {
        MonoSpark {
            engine: SparkEngine::new(strip),
            hue: 0.0,
            decay: 255,
            current_brightness: 0,
        }
    }

    pub fn new_noaccel(strip: usize) -> MonoSpark {
        MonoSpark {
            engine: SparkEngine::new_noaccel(strip),
            hue: 0.0,
            decay: 255,
            current_brightness: 0,
        }
    }

    pub fn speed(&self) -> isize {
        self.engine.current_speed
    }

    pub fn is_active(&self) -> bool {
        self.engine.is_active() && (self.current_brightness != 0)
    }

    pub fn deactivate(&mut self) {
        self.engine.deactivate();
    }

    pub fn reset(
        &mut self,
        hue: f32,
        initial_speed: isize,
        decay: u8,
        initial_brightness: u8,
        position: isize,
    ) {
        self.hue = hue;
        self.decay = decay;
        self.current_brightness = initial_brightness;
        self.engine.reset(initial_speed, position);
    }

    pub fn process(&mut self, led_strip: &mut LEDStrip) {
        if !self.is_active() {
            return;
        }
        let color = Color::from_hsv(self.hue, 1.0, self.current_brightness as f32 / 255.0);
        self.engine.process(led_strip, color);
        if self.engine.going_down() || self.engine.accel == 0 {
            self.current_brightness = led::decay(self.current_brightness, 0, self.decay);
        }
    }
}

#[derive(Clone, Copy)]
pub struct ColorSpark {
    engine: SparkEngine,
    hue: f32,
    decay: f32,
    current_sat: f32,
}

impl ColorSpark {
    pub fn new(strip: usize) -> ColorSpark {
        ColorSpark {
            engine: SparkEngine::new(strip),
            hue: 0.0,
            decay: 0.0,
            current_sat: 0.0,
        }
    }

    pub fn reset(&mut self, hue: f32, decay: f32, initial_speed: isize, position: isize) {
        self.hue = hue;
        self.decay = decay;
        self.current_sat = 0.0;
        self.engine.reset(initial_speed, position);
    }

    pub fn deactivate(&mut self) {
        self.engine.deactivate();
    }

    pub fn process(&mut self, led_strip: &mut LEDStrip) {
        let color = Color::from_hsv(self.hue, self.current_sat, 1.0);
        self.engine.process(led_strip, color);
        if self.engine.going_down() {
            self.current_sat += (1.0 - self.current_sat) * self.decay;
        }
    }
}

pub struct FallingSparks {
    engine: SparkEngine,
    color: Color,
    hue: Option<f32>,
    sat: f32,
    initial_speed: isize,
}

impl FallingSparks {
    pub fn new(strip: usize, color: Color) -> FallingSparks {
        FallingSparks {
            engine: SparkEngine::new(strip),
            color,
            hue: None,
            sat: 0.0,
            initial_speed: 0,
        }
    }

    pub fn new_slow(strip: usize, color: Color) -> FallingSparks {
        FallingSparks {
            engine: SparkEngine::new_accel(strip, 2),
            color,
            hue: None,
            sat: 0.0,
            initial_speed: 0,
        }
    }

    pub fn initial_speed(&self) -> isize {
        self.initial_speed
    }

    pub fn is_active(&self) -> bool {
        self.engine.is_active()
    }

    pub fn deactivate(&mut self) {
        self.engine.deactivate();
    }

    pub fn set_hue(&mut self, hue: f32) -> &mut FallingSparks {
        self.hue = Some(hue);
        self.sat = 1.0;
        self
    }

    pub fn reset(&mut self, initial_speed: isize, initial_position: isize) {
        self.initial_speed = initial_speed;
        self.engine.reset(initial_speed, initial_position);
    }

    pub fn fade(&mut self) -> &mut FallingSparks {
        self.sat *= 0.7;
        self
    }

    pub fn process(&mut self, led_strip: &mut LEDStrip) {
        let color = match self.hue {
            Some(hue) => Color::from_hsv(hue, self.sat, 0.5),
            None => self.color,
        };
        self.engine.process(led_strip, color);
    }
}

#[derive(Clone, Copy)]
struct SparkEngine {
    strip: isize,
    current_speed: isize,
    current_position: isize,
    accel: isize,
}

impl SparkEngine {
    fn new(strip: usize) -> SparkEngine {
        SparkEngine {
            strip: strip as isize,
            current_speed: 0,
            current_position: -1,
            accel: ACCEL,
        }
    }

    pub fn new_noaccel(strip: usize) -> SparkEngine {
        SparkEngine {
            strip: strip as isize,
            current_speed: 0,
            current_position: -1,
            accel: 0,
        }
    }

    pub fn new_accel(strip: usize, accel: isize) -> SparkEngine {
        SparkEngine {
            strip: strip as isize,
            current_speed: 0,
            current_position: -1,
            accel,
        }
    }

    fn reset(&mut self, initial_speed: isize, initial_position: isize) {
        self.current_speed = initial_speed;
        self.current_position = initial_position << 6;
    }

    fn is_active(&self) -> bool {
        self.current_position >= 0
    }

    fn deactivate(&mut self) {
        self.current_position = -1;
    }

    fn going_down(&self) -> bool {
        self.current_speed < 0
    }

    fn process(&mut self, led_strip: &mut LEDStrip, color: Color) {
        if !self.is_active() {
            return;
        }
        let start_pos = ISTRIP_LENGTH * self.strip;

        let next_position = self.current_position + self.current_speed;

        let pos = self.current_position >> 6;
        if pos < ISTRIP_LENGTH {
            led_strip.set_led(start_pos + pos, color);
        }

        self.current_position = next_position;
        self.current_speed = ((self.current_speed << 2) - self.accel) >> 2;
    }
}

pub struct FireWorks {
    mono_sparks: [MonoSpark; SPARK_NUM],
    color_sparks: [ColorSpark; STRIP_NUM],
}

impl FireWorks {
    pub fn new() -> FireWorks {
        FireWorks {
            mono_sparks: core::array::from_fn(|i| i + 1).map(|sn| MonoSpark::new(sn / SPARKS_PER_STRIP)),
            color_sparks: core::array::from_fn(|i| i + 1).map(|strip| ColorSpark::new(strip)),
        }
    }
}

impl Show for FireWorks {
    fn title(&self) -> &'static str {
        "Fireworks"
    }

    fn reset(&mut self, _iface: &mut Interface<'_>) {
        for ms in self.mono_sparks.iter_mut() {
            ms.deactivate();
        }
        for cs in self.color_sparks.iter_mut() {
            cs.deactivate();
        }
    }

    fn step(&mut self, interface: &mut Interface<'_>) -> StepResult {
        interface.led_strip().black();
        for sp in self.mono_sparks.iter_mut() {
            sp.process(&mut interface.led_strip());
        }
        for sp in self.color_sparks.iter_mut() {
            sp.process(&mut interface.led_strip());
        }
        interface.write_spi();
        if !self.mono_sparks.iter().any(|sp| sp.is_active()) {
            if interface.random().value() < SPARK_PROB
                || interface.button_state() == ButtonState::ShortPressed
            {
                interface.led_on();
                let hue = interface.random().value();
                for sp in self.mono_sparks.iter_mut() {
                    let speed = interface.random().value8() as isize;
                    let decay = interface.random().value8() >> 2;
                    let brightness = 127 + interface.random().value8() % 128;
                    sp.reset(hue, speed, decay, brightness, 0);
                }
                for strip in 0..STRIP_NUM {
                    let start = strip * SPARKS_PER_STRIP;
                    let end = start + SPARKS_PER_STRIP;
                    let speed = (start..end).map(|i| self.mono_sparks[i].speed()).max().unwrap();
                    let decay = 0.1;
                    self.color_sparks[strip].reset(hue + 60. / 360. % 1.0, decay, speed, 0);
                }
            } else {
                interface.led_off();
            }
        }
        StepResult::Running
    }
}

const SNOW_SPARKS_PER_STRIP: usize = 2;
const SNOW_SPARK_NUM: usize = SNOW_SPARKS_PER_STRIP * STRIP_NUM;

pub struct SnowSparks {
    sparks: [FallingSparks; SNOW_SPARK_NUM],
    hue: f32,
}

impl SnowSparks {
    pub fn new() -> SnowSparks {
        SnowSparks {
            sparks: core::array::from_fn(|i| i + 1).map(|sn| {
                FallingSparks::new(sn / SNOW_SPARKS_PER_STRIP, Color { r: 32, g: 32, b: 32 })
            }),
            hue: 1.0,
        }
    }
}

impl Show for SnowSparks {
    fn title(&self) -> &'static str {
        "Snow"
    }

    fn reset(&mut self, _iface: &mut Interface<'_>) {
        self.hue = 1.0;
        for s in self.sparks.iter_mut() {
            s.deactivate();
        }
    }

    fn step(&mut self, interface: &mut Interface<'_>) -> StepResult {
        interface.led_strip().black();
        for fs in self.sparks.iter_mut() {
            let was_active = fs.is_active();
            fs.process(&mut interface.led_strip());
            if !fs.is_active() {
                if was_active {
                    let speed = match fs.initial_speed() {
                        0 => 192,
                        s => (s * 4) / 5,
                    };
                    if speed > 1 {
                        fs.fade().reset(speed, 0);
                    }
                } else if interface.random().value() < SPARK_PROB * 0.7 {
                    fs.set_hue(self.hue).reset(0, STRIP_LENGTH as isize - 1);
                    self.hue = (self.hue + 5.0 / 360.0) % 1.0;
                }
            }
        }
        interface.write_spi();
        StepResult::Running
    }
}

pub struct SparkFall {
    sparks: [FallingSparks; SPARK_NUM],
}

impl SparkFall {
    pub fn new() -> SparkFall {
        let pink = Color { r: 32, g: 0, b: 32 };
        SparkFall {
            sparks: core::array::from_fn(|i| i + 1)
                .map(|sn| FallingSparks::new_slow(sn / SPARKS_PER_STRIP, pink)),
        }
    }
}

impl Show for SparkFall {
    fn title(&self) -> &'static str {
        "Spark Fall"
    }

    fn reset(&mut self, _iface: &mut Interface<'_>) {
        for s in self.sparks.iter_mut() {
            s.deactivate();
        }
    }

    fn step(&mut self, interface: &mut Interface<'_>) -> StepResult {
        interface.led_strip().black();
        for fs in self.sparks.iter_mut() {
            if !fs.is_active() && interface.random().value() < SPARK_PROB {
                fs.reset(0, STRIP_LENGTH as isize - 1);
            }
            fs.process(&mut interface.led_strip());
        }
        interface.delay_ms(10);
        interface.write_spi();
        StepResult::Running
    }
}

pub struct Explosion {
    sparks: [MonoSpark; SPARKS_PER_STRIP],
}

impl Explosion {
    pub fn new(strip_num: usize) -> Explosion {
        Explosion {
            sparks: core::array::from_fn(|_i| MonoSpark::new_noaccel(strip_num)),
        }
    }

    pub fn explode(&mut self, pos: usize, explosion_hue: f32, interface: &mut Interface<'_>) {
        for s in &mut self.sparks {
            let speed = (interface.random().value8()) as isize - 128;
            s.reset(explosion_hue, speed, 64, 255, pos as isize);
        }
    }

    pub fn process(&mut self, interface: &mut Interface<'_>) {
        if !self.is_active() {
            return;
        }

        for spark in self.sparks.iter_mut() {
            spark.process(&mut interface.led_strip())
        }
    }

    pub fn reset(&mut self) {
        for s in self.sparks.iter_mut() {
            s.deactivate();
        }
    }

    pub fn is_active(&self) -> bool {
        self.sparks.iter().any(|s| s.is_active())
    }
}

pub struct Explosions {
    explosions: [Explosion; STRIP_NUM],
}

impl Explosions {
    pub fn new() -> Explosions {
        Explosions {
            explosions: core::array::from_fn(|strip_num| Explosion::new(strip_num)),
        }
    }

    pub fn explode(
        &mut self,
        strip_num: usize,
        pos: usize,
        explosion_hue: f32,
        interface: &mut Interface<'_>,
    ) {
        self.explosions[strip_num].explode(pos, explosion_hue, interface)
    }

    pub fn no_explosion_on_strip(&self, strip_num: usize) -> bool {
        !self.explosions[strip_num].is_active()
    }

    pub fn process(&mut self, interface: &mut Interface<'_>) {
        for explosion in self.explosions.iter_mut() {
            explosion.process(interface)
        }
    }

    pub fn reset(&mut self) {
        for e in self.explosions.iter_mut() {
            e.reset();
        }
    }
}
