use maeth::{matrix::MatrixMN, vector::VecN};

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

fn main() {
    println!("Hello, world!");
    let v1 = VecN([3.0, 4.0, 5.0]);
    let v2 = VecN([6.0, 8.0, 10.0]);
    println!("v1: {v1:?}");
    println!("v2: {v2:?}");
    println!("v1 + v2 = {:?}", v1 + v2);
    println!("v1 * v2 = {:?}", v1 * v2);
    println!("v1 - v2 = {:?}", v1 - v2);
}
