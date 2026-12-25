// //! Trying to use my matrix|vector library.
// use std::{thread, time::Duration};
//
// use maeth::{
//     linalg::matrix_mn::{self, rotate_3d_row_simplified},
//     linalg::vector::VecN,
// };
//
// type Vec3 = VecN<f32, 3>;
//
// /// Total screen **width** in characters
// const WIDTH: u16 = 160;
// /// Total screen **height** in characters
// const HEIGHT: u16 = 44;
// const BUF_LEN: usize = (WIDTH * HEIGHT) as usize;
// const BACKGROUND_ASCII_CODE: u8 = b' ';
// /// modifies z axis
// const DISTANCE_FROM_CAM: f32 = 100.0; // 100.0;
// /// perspective projection scale factor
// const K1: f32 = 40.0;
// /// How fast the angle increment
// const INCREMENT_SPEED: f32 = 0.6;
// /// Time between frames in **milli seconds**
// const SLEEP_DURATION: u64 = 16;
//
// type Trig =
//     Box<dyn for<'b> Fn(&'b matrix_mn::MatrixMN<f32, 3, 1>) -> matrix_mn::MatrixMN<f32, 3, 1>>;
//
// #[derive(Default)]
// #[rustfmt::skip]
// struct CosSin {
//     xs: f32, xc: f32,
//     ys: f32, yc: f32,
//     zs: f32, zc: f32,
// }
//
// /// Will be used together with arrays `buf: [u8]` and `z_buf: [f32]`
// pub struct Data {
//     rads: Vec3,
//     hor_off: f32,
//     sin_xyz: [f32; 3],
//     cos_xyz: [f32; 3],
// }
//
// // /// WARN huge performance cost, because of repeated matrix multiplication when angle is known
// // fn get_trig(rads: &Vec3) -> Trig {
// //     Box::new(linalg::matrix_mn::get_rotate_3d_col(rads.0[0], rads.0[1], rads.0[2]))
// // }
//
// impl Data {
//     fn trig_update(&mut self) {
//         self.sin_xyz = [
//             self.rads.0[0].sin(),
//             self.rads.0[1].sin(),
//             self.rads.0[2].sin(),
//         ];
//         self.cos_xyz = [
//             self.rads.0[0].cos(),
//             self.rads.0[1].cos(),
//             self.rads.0[2].cos(),
//         ];
//     }
//
//     fn get_dim(&mut self, point: &[f32; 3]) -> VecN<f32, 3> {
//         rotate_3d_row_simplified(point, &self.sin_xyz, &self.cos_xyz)
//     }
//
//     #[allow(clippy::cast_possible_truncation)]
//     fn calc_surface(&mut self, cube: Vec3, c: u8, z_buf: &mut [f32], buf: &mut [u8]) {
//         // let mut dim = (self.trig)(&MatrixMN::from([[cube.0[0]], [cube.0[1]], [cube.0[2]]]));
//         let mut dim = self.get_dim(&cube.0);
//         dim.0[2] += DISTANCE_FROM_CAM;
//         let ooz = 1_f32 / (&dim.0[2]);
//         let xp = (f32::from(WIDTH) / 2.0 + self.hor_off + K1 * ooz * dim.0[0] * 2.0) as i32;
//         let yp = (f32::from(HEIGHT) / 2.0 + K1 * ooz * dim.0[1]) as i32;
//         let idx = xp.saturating_add(yp.saturating_mul(i32::from(WIDTH)));
//         if idx >= 0 {
//             #[allow(clippy::cast_sign_loss)]
//             let idx = idx as usize;
//             if idx < BUF_LEN && ooz > z_buf[idx]
//             // if within BUF and closer than current at that point
//             {
//                 z_buf[idx] = ooz; // set how close point is
//                 buf[idx] = c;
//             }
//         }
//     }
//
//     pub fn animate_cube(
//         &mut self,
//         cube_width: f32,
//         hor_off_mod: f32,
//         z_buf: &mut [f32],
//         buf: &mut [u8],
//     ) {
//         let z = cube_width;
//         self.hor_off = cube_width * hor_off_mod;
//         let mut x = -z;
//         while x < z {
//             x += INCREMENT_SPEED;
//             let mut y = -z;
//             while y < z {
//                 y += INCREMENT_SPEED;
//                 self.calc_surface(VecN([x, y, -z]), b'@', z_buf, buf);
//                 self.calc_surface(VecN([z, y, x]), b'$', z_buf, buf);
//                 self.calc_surface(VecN([-z, y, -x]), b'~', z_buf, buf);
//                 self.calc_surface(VecN([-x, y, z]), b'#', z_buf, buf);
//                 self.calc_surface(VecN([x, -z, -y]), b';', z_buf, buf);
//                 self.calc_surface(VecN([x, z, y]), b'+', z_buf, buf);
//             }
//         }
//     }
// }
//
// fn main() {
//     // let rads = VecN([0.05_f32, 0.03, 0.01]);
//     // let trig = &get_trig(&rads);
//     // let cube = VecN([1.0, 2.0, 3.0]);
//     // let mat = calc_xyz(cube, trig);
//     // println!("mat: {mat:?}");
//     let mut data = Data {
//         rads: VecN::new([0.0, 0.0, 0.0]),
//         hor_off: 0.0,
//         // trig: get_trig(&VecN::new([0.0, 0.0, 0.0])),
//         sin_xyz: [0.0, 0.0, 0.0],
//         cos_xyz: [0.0, 0.0, 0.0],
//     };
//
//     #[allow(clippy::large_stack_arrays)]
//     let mut z_buf: [f32; BUF_LEN] = [0f32; BUF_LEN];
//     #[allow(clippy::large_stack_arrays)]
//     let mut buf: [u8; BUF_LEN] = [0u8; BUF_LEN];
//
//     print!("\x1b[2J"); // clear screen
//     print!("\x1b[?25l"); // hide cursor
//
//     loop {
//         buf.fill(BACKGROUND_ASCII_CODE);
//         z_buf.fill(0.0);
//
//         data.trig_update();
//         data.animate_cube(20.0, 0.0, &mut z_buf, &mut buf);
//         // data.animate_cube(10.0, 1.0, &mut z_buf, &mut buf);
//         // data.animate_cube(5.0, 8.0, &mut z_buf, &mut buf);
//
//         print!("\x1b[H"); // move cursor home
//
//         // NOTE the best one (have the least print calls, easier for the terminal)
//         for i in 0..(HEIGHT - 1) {
//             let from = usize::from(i * WIDTH);
//             let to = usize::from((i + 1) * WIDTH);
//             let s = str::from_utf8(&buf[from..to]).unwrap();
//             println!("{s}");
//         }
//
//         // spinning velocity
//         data.rads.0[0] += 0.05;
//         data.rads.0[1] += 0.03;
//         data.rads.0[2] += 0.01;
//         thread::sleep(Duration::from_millis(SLEEP_DURATION));
//     }
// }
fn main() {
    todo!()
}
