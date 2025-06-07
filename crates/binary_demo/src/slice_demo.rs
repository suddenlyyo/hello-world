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

/// 向量切片
//向量（Vec）在 Rust 中可以被理解为动态大小的可变数组，但它与固定大小的数组有重要区别
#[test]
pub fn vec_slice_demo() {
    let vec = vec![10, 20, 30, 40];
    let slice = &vec[0..2]; // 类型: &[i32]，内容 [10, 20]
    assert_eq!(slice, &[10, 20]);
    //&[10, 20] 的本质
    // 匿名数组：[10, 20] 是一个在栈上分配的临时数组，类型是 [i32; 2]

    // 隐式转换：& 操作符将这个数组自动转换为切片 &[i32]

    // 生命周期：这个临时数组的生命周期仅限于当前表达式
}
