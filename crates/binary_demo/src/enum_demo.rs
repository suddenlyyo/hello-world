enum Status {
    Rich = 1,
    Poor = 2,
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
