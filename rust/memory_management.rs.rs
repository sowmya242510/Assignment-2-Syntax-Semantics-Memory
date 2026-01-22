fn main() {
    let v = vec![1, 2, 3, 4, 5];
    print_vector(&v);
}

fn print_vector(v: &Vec<i32>) {
    println!("{:?}", v);
}
