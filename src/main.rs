use maeth::vector::VecN;

fn main() {
    println!("Hello, world!");
    let v1 = VecN([3.0, 4.0, 5.0]);
    let v2 = VecN([6.0, 8.0, 10.0]);
    println!("v1: {v1:?}");
    println!("v2: {v2:?}");
    println!("v1 + v2 = {:?}", v1.clone() + v2.clone());
    println!("v1 * v2 = {:?}", v1.clone() * v2.clone());
    println!("v1 - v2 = {:?}", v1 - v2);
}
