use std::f32::consts::PI;

use maeth::{
    matrix::{self, MatrixMN},
    vector::VecN,
};

fn main() {
    println!("Hello, world!");
    // calc_trig();
    // maeth::big_num::run();

    let theta = PI / 2.0;
    let v = matrix::from_arr([[1f64], [2f64], [3f64]]);

    let trig = matrix::get_rotate_3d_col::<f64, 1>(theta, theta, theta);
    let rot = trig(&v);
    println!("{rot}");
    println!(
        "{}",
        matrix::from_arr([
            [1f64 / 3.0, 2f64 * 58.0, 3f64],
            [1f64, 2f64, 3f64],
            [1f64, 2f64, 3f64]
        ])
    );
}
