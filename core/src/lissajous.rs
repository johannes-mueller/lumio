use crate::{
    conf::*, interface::Interface, led::{BLACK, Color, GREEN}, math8::{iscale8, sat8}, player::{Show, StepResult}, signals::SineOsc, sine::Sine, usb_writeln,
};

use core::f32::consts::PI;



pub struct Lissajous {
    sine_y: Sine,
    sine_phi: Sine,

    angle: isize,
}


impl Lissajous {
    pub fn new() -> Self {
        let sine_y = Sine::new(25, 402, 19);
        let sine_phi = Sine::new(0, 41, 23);

        // let phase_iterations = (phase_phi * sine_y.frames_per_wave()) as u32;
        // for _ in 0..phase_iterations {
        //     sine_y.update();
        // }

        Lissajous {
            sine_y,
            sine_phi,
            angle: 0
        }
    }
}


impl Show for Lissajous {
    fn title(&self) -> &'static str {
        "Lissajous"
    }

    fn reset(&mut self, _iface: &mut Interface<'_>) {
        self.sine_y.reset();
        self.sine_phi.reset();
        self.angle = 0;
    }

    fn step(&mut self, iface: &mut Interface<'_>) -> StepResult {
        self.angle += 1;
        let center = self.angle >> 6;
        self.sine_phi.set_center(center);
        iface.led_strip().black_decay(12);

        let pos_y = self.sine_y.process();
        let pos_phi = self.sine_phi.process();

        let pos = pos_y as isize + STRIP_LENGTH as isize * pos_phi as isize;

        let strip_length = STRIP_LENGTH as isize;
        let start = pos_phi as isize * strip_length;
        let end = start + strip_length;

        iface.led_strip().set_led(pos, GREEN);

        iface.write_spi();

        StepResult::Running
    }
}
