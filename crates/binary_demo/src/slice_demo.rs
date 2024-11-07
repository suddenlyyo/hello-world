/// 字符串切片
#[test]
pub fn string_slice_demo() {
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{}, {}", hello, world);
}
/// 数组切片
#[test]
pub fn array_slice_demo() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    assert_eq!(slice, &[2, 3]);
}
