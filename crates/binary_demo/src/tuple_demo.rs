/**
 * 元组测试demo
 */
#[allow(dead_code, unused_variables)]
#[test]
pub fn tup_demo() {
    let tup = (500, 6.4, 1);

    let (x, y, z) = tup;

    println!("The value of y is: {}", y);
}
