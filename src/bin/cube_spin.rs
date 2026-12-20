//! Animate spinning cubes

use std::{thread::sleep, time::Duration};

/// Total screen **width** in characters
const WIDTH: u16 = 160;
/// Total screen **height** in characters
const HEIGHT: u16 = 44;
const BUF_LEN: usize = (WIDTH * HEIGHT) as usize;
const BACKGROUND_ASCII_CODE: u8 = b' ';
/// modifies z axis
const DISTANCE_FROM_CAM: f32 = 100.0;
/// perspective projection scale factor
const K1: f32 = 40.0;

/// How fast the angle increment
const INCREMENT_SPEED: f32 = 0.6;
/// Time between frames in **milli seconds**
const SLEEP_DURATION: u64 = 16;

#[derive(Default)]
#[rustfmt::skip]
struct Vec3 { x: f32, y: f32, z: f32 }

#[derive(Default)]
#[rustfmt::skip]
struct Trig {
    xs: f32, xc: f32,
    ys: f32, yc: f32,
    zs: f32, zc: f32,
}

/// Will be used together with arrays `buf: [u8]` and `z_buf: [f32]`
#[derive(Default)]
pub struct Data {
    rads: Vec3,
    cube: Vec3,
    hor_off: f32,
    trig: Trig,
}
impl Data {
    #[rustfmt::skip]
    fn trig_update(&mut self) {
        self.trig = Trig {
            xs: self.rads.x.sin(), xc: self.rads.x.cos(),
            ys: self.rads.y.sin(), yc: self.rads.y.cos(),
            zs: self.rads.z.sin(), zc: self.rads.z.cos(),
        }
    }

    fn calc_xyz(&mut self) -> Vec3 {
        let cube = &self.cube;
        let t = &self.trig;
        Vec3 {
            #[rustfmt::skip]
            x: cube.y * t.xs * t.ys * t.zc
             - cube.z * t.xc * t.ys * t.zc
             + cube.y * t.xc * t.zs
             + cube.z * t.xs * t.zs
             + cube.x * t.yc * t.zc,
            #[rustfmt::skip]
            y: cube.y * t.xc * t.zc
             + cube.z * t.xs * t.zc
             - cube.y * t.xs * t.ys * t.zs
             + cube.z * t.xc * t.ys * t.zs
             - cube.x * t.yc * t.zs,
            #[rustfmt::skip]
            z: cube.z * t.xc * t.yc
             - cube.y * t.xs * t.yc
             + cube.x * t.ys
             + DISTANCE_FROM_CAM,
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn calc_surface(&mut self, x: f32, y: f32, z: f32, c: u8, z_buf: &mut [f32], buf: &mut [u8]) {
        self.cube = Vec3 { x, y, z };
        let dim = self.calc_xyz();
        let ooz: f32 = 1.0 / (&dim.z);
        let xp = (f32::from(WIDTH) / 2.0 + self.hor_off + K1 * ooz * dim.x * 2.0) as i32;
        let yp = (f32::from(HEIGHT) / 2.0 + K1 * ooz * dim.y) as i32;
        let idx = xp + yp * i32::from(WIDTH);
        if idx >= 0 {
            #[allow(clippy::cast_sign_loss)]
            let idx = idx as usize;
            if idx < BUF_LEN && ooz > z_buf[idx]
            // if within BUF and closer than current at that point
            {
                z_buf[idx] = ooz; // set how close point is
                buf[idx] = c;
            }
        }
    }

    /// Animate one spinning cube.
    /// Need to be put in a loop where each iteration you must reset both
    /// `buf` and `z_buf`, and also print the contents of `buf` each iteration.
    pub fn animate_cube(
        &mut self,
        cube_width: f32,
        hor_off_mod: f32,
        z_buf: &mut [f32],
        buf: &mut [u8],
    ) {
        let z = cube_width;
        self.hor_off = cube_width * hor_off_mod;
        let mut x = -z;
        while x < z {
            x += INCREMENT_SPEED;
            let mut y = -z;
            while y < z {
                y += INCREMENT_SPEED;
                self.calc_surface(x, y, -z, b'@', z_buf, buf);
                self.calc_surface(z, y, x, b'$', z_buf, buf);
                self.calc_surface(-z, y, -x, b'~', z_buf, buf);
                self.calc_surface(-x, y, z, b'#', z_buf, buf);
                self.calc_surface(x, -z, -y, b';', z_buf, buf);
                self.calc_surface(x, z, y, b'+', z_buf, buf);
            }
        }
    }
}

/// # Panics
/// Will panic if converting a slice of `buf[u8]` into a `&str` fails.
/// Could also panic (theoretically) if a buf access is _out-of-bounds_.
pub fn main() {
    let mut data = Data::default();

    #[allow(clippy::large_stack_arrays)]
    let mut z_buf: [f32; BUF_LEN] = [0f32; BUF_LEN];
    #[allow(clippy::large_stack_arrays)]
    let mut buf: [u8; BUF_LEN] = [0u8; BUF_LEN];

    print!("\x1b[2J"); // clear screen
    print!("\x1b[?25l"); // hide cursor

    loop {
        buf.fill(BACKGROUND_ASCII_CODE);
        z_buf.fill(0.0);

        data.trig_update();
        data.animate_cube(20.0, -2.0, &mut z_buf, &mut buf);
        data.animate_cube(10.0, 1.0, &mut z_buf, &mut buf);
        data.animate_cube(5.0, 8.0, &mut z_buf, &mut buf);

        print!("\x1b[H"); // move cursor home

        // NOTE the best one (have the least print calls, easier for the terminal)
        for i in 0..(HEIGHT - 1) {
            let from = usize::from(i * WIDTH);
            let to = usize::from((i + 1) * WIDTH);
            let s = str::from_utf8(&buf[from..to]).unwrap();
            println!("{s}");
        }

        // spinning velocity
        data.rads.x += 0.05;
        data.rads.y += 0.03;
        data.rads.z += 0.01;
        sleep(Duration::from_millis(SLEEP_DURATION));
    }
    // print!("\033[?25h"); // show cursor
}
