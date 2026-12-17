fn main() {
    println!("Hello hello world");

    let closure_concept = |x| x + 2;

    let result = closure_concept(5);
    println!("return result from closure: {}", result);
}

fn closure_fn_concept() {}
