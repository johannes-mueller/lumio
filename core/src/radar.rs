use crate::{
    button::ButtonState,
    conf::{STRIP_LENGTH, STRIP_NUM},
    interface::Interface,
    led::{Color, GREEN},
    player::{Show, StepResult},
};


const ECHO_PROB: u8 = 0;
const STAR_PROB: u8 = 3;
const STAR_REMAIN_TIME: u32 = 1025;
const STAR_WIDTH: isize = 7;
const STAR_HEIGHT: isize = 17;

const STAR: &'static [u8] = &[
    0,0,0,1,0,0,0,
    0,0,0,1,0,0,0,
    0,0,0,1,0,0,0,
    0,0,1,1,1,0,0,
    0,0,1,1,1,0,0,
    0,0,1,1,1,0,0,
    1,1,1,1,1,1,1,
    0,1,1,1,1,1,0,
    0,1,1,1,1,1,0,
    0,1,1,1,1,1,0,
    0,1,1,1,1,1,0,
    0,0,1,1,1,0,0,
    0,0,1,1,1,0,0,
    0,1,1,0,1,1,0,
    0,1,0,0,0,1,0,
    0,1,0,0,0,1,0,
    1,0,0,0,0,0,1,
];

pub struct RandomRadar {
    current_strip_double: usize,
    star_pos: isize,
    star_remain: u32
}


impl RandomRadar {
    pub fn new() -> RandomRadar {
        RandomRadar {
            current_strip_double: 0,
            star_pos: 0,
            star_remain: 0,
        }
    }

    fn process_star(&mut self, iface: &mut Interface<'_>) {
        let star_start_strip = self.star_pos / (STRIP_LENGTH as isize);
        let current_strip = (self.current_strip_double as isize) / 2;

        let dist = current_strip - star_start_strip;
        let dist = if dist < 0 {
            dist + STRIP_NUM as isize
        } else {
            dist
        };
        if dist >= 0 && dist < STAR_WIDTH {

            let star_alt = self.star_pos % (STRIP_LENGTH as isize);
            let strip_start = current_strip * STRIP_LENGTH as isize;
            for i in 0isize..STAR_HEIGHT {
                let pos = strip_start + star_alt + i;
                let array_pos = ((STAR_WIDTH*STAR_HEIGHT-1) - (dist + i * STAR_WIDTH)) as usize;
                if STAR[array_pos] != 0 {
                    iface.led_strip().set_led(pos, GREEN);
                }
            }
        }
        self.star_remain -= 1;
    }

    fn new_star(&mut self, iface: &mut Interface<'_>) {
        self.star_remain = STAR_REMAIN_TIME;
        let star_strip = iface.random().value32(STRIP_NUM as u32) as usize;
        let star_alt = iface.random().value32(STRIP_LENGTH as u32 - STAR_HEIGHT as u32) as usize;
        self.star_pos = (star_strip * STRIP_LENGTH + star_alt) as isize;

    }
}

impl Show for RandomRadar {
    fn title(&self) -> &'static str {
        "Radaro"
    }

    fn reset(&mut self, iface: &mut Interface<'_>) {
        iface.led_strip().black();
    }

    fn step(&mut self, iface: &mut Interface<'_>) -> StepResult {
        for i in 0..STRIP_LENGTH {
            let pos = STRIP_LENGTH * self.current_strip_double / 2 + i;
            let color = if iface.random().value8() < ECHO_PROB {
                Color { r: 0, g: 255, b: 0 }
            } else {
                Color { r: 0, g: 64, b: 0 }
            };
            iface.led_strip().set_led(pos as isize, color);
        }
        if self.star_remain > 0 {
            self.process_star(iface);
        } else {
            if iface.random().value8() < STAR_PROB {
                self.new_star(iface);
            }
        }
        if iface.button_state() == ButtonState::ShortPressed {
            self.new_star(iface);
        }

        self.current_strip_double = (self.current_strip_double + 1) % (STRIP_NUM * 2);

        iface.led_strip().black_decay(32);

        iface.write_spi();

        StepResult::Running
    }
}
