/**
 * 数字类型demo
 */
#[allow(dead_code)]
#[test]
pub fn pow_demo() {
    let base = 2u32;
    let exponent = 8;
    let result = base.pow(exponent);
    println!("{}^{} = {}", base, exponent, result);
}
