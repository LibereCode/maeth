use std::f32::consts::PI;

use maeth::{cube_spin, matrix::MatrixMN, vector::VecN};

/// # TODO:
fn _cube_run() {
    fn rotation_y(theta: f32) -> MatrixMN<f32, 3, 3> {
        let (s, c) = theta.sin_cos();
        MatrixMN([VecN([c, 0.0, s]), VecN([0.0, 1.0, 0.0]), VecN([-s, 0.0, c])])
    }

    let cube: MatrixMN<f32, 3, 8> = MatrixMN([
        VecN([-1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0]), // x
        VecN([-1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0]), // y
        VecN([-1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0]), // z
    ]);
    let angle = 0.01;
    let mut frame = rotation_y(angle) * cube;
    loop {
        frame = rotation_y(angle) * frame;
        for i in 0..3 {
            for j in 0..8 {
                print!("{:7.3} ", frame.0[i].0[j]);
            }
            println!();
        }
    }
}

fn matrix_x(theta: f32) -> MatrixMN<f32, 3, 3> {
    MatrixMN([
        VecN([1.0, 0.0, 0.0]),                  // x
        VecN([0.0, theta.cos(), -theta.sin()]), // y
        VecN([0.0, theta.sin(), theta.cos()]),  // z
    ])
}
fn matrix_y(theta: f32) -> MatrixMN<f32, 3, 3> {
    MatrixMN([
        VecN([theta.cos(), 0.0, theta.sin()]),  // x
        VecN([0.0, 1.0, 0.0]),                  // y
        VecN([-theta.sin(), 0.0, theta.cos()]), // z
    ])
}
fn matrix_z(theta: f32) -> MatrixMN<f32, 3, 3> {
    MatrixMN([
        VecN([theta.cos(), -theta.sin(), 0.0]), // x
        VecN([theta.sin(), theta.cos(), 0.0]),  // y
        VecN([0.0, 0.0, 1.0]),                  // z
    ])
}

fn calc_trig() {
    let [rads_x, rads_y, rads_z] = [PI / 2f32, PI / 3f32, PI / 4f32];
    let width = 20_f32;
    let v: VecN<f32, 3> = [width, -width, -width].into();
    let [mat_x, mat_y, mat_z] = [matrix_x(rads_x), matrix_y(rads_y), matrix_z(rads_z)];
    println!("{mat_x:#?},{mat_y:#?},{mat_z:#?}");
    let mat_xyz = mat_x * mat_y * mat_z;
    println!("{mat_xyz:#?}");
}

fn main() {
    println!("Hello, world!");
    // cube_spin::run();
    // calc_trig();
    maeth::big_num::run();
}
