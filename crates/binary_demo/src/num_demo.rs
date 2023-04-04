/// # 标量（scalar）类型表示单个值。Rust 有 4 个基本的标量类型：整型、浮点型、布尔型和字符
/// ***
/// # 整数类型
/// ## 有符号整型以 i 开始，i 是英文单词 integer 的首字母，与之相反的是 u，代表无符号 unsigned 类型，有符号和无符号表示数字能否取负数
/// | 长度 | 有符号类型 | 无符号类型 |
/// | :--- | :----: | ---: |
/// |8 位 | i8 | u8 |
/// |16 位 | i16 |u16 |
/// |32 位 | i32 |u32 |
/// |64 位 | i64 |u64 |
/// |128 位 | i128 |u128 |
/// |arch | isize |usize |
/// ```
/// 每个有符号类型规定的数字范围是 -(2n - 1) ~ 2n - 1 - 1，其中 n 是该定义形式的位长度。所以 i8 可存储数字范围是 -(27) ~ 27 - 1，即 -128 ~ 127。无符号类型可以存储的数字范围是 0 ~ 2n - 1，所以 u8 能够存储的数字为 0 ~ 28 - 1，即 0 ~ 255。
/// 此外，isize 和 usize 类型取决于程序运行的计算机体系结构，在表中表示为“arch”：若使用 64 位架构系统则为 64 位，若使用 32 位架构系统则为 32 位。
/// 你可按上面表格所示的任意形式来编写整型的字面量。注意，可能属于多种数字类型的数字字面量允许使用类型后缀来指定类型，例如 57u8。数字字面量还可以使用 _ 作为可视分隔符以方便读数，如 1_000，此值和 1000 相同。
/// ```
///***
///数字运算
#[test]
fn t() {
    // addition
    let _sum = 5 + 10;

    // subtraction
    let _difference = 95.5 - 4.3;

    // multiplication
    let _product = 4 * 30;

    // division
    let _quotient = 56.7 / 32.2;
    let _floored = 2 / 3; // Results in 0

    // remainder
    let _remainder = 43 % 5;
}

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
