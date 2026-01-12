fn main() {
    println!("Hello, world!");

    let res: u32 = sum(1, 2);
    println!("{}", res);
}

fn sum(a: u32, b: u32) -> u32 {
    a + b
}


