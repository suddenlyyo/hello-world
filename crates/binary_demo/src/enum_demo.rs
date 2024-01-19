#[allow(dead_code)]
enum Status {
    Rich = 888,
    Poor = 002,
}

#[test]
fn enum_test() {
    println!("Rich is {}", Status::Rich as isize);

    let status = Status::Poor;
    
    match status {
        Status::Rich => println!("The rich have lots of money!"),
        Status::Poor => println!("The poor have no money..."),
    }
}
