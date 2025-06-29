/// # 标量（scalar）类型表示单个值。
/// Rust 有 4 个基本的标量类型：整型、浮点型、布尔型和字符。
///
/// ## 整数类型
///
/// 有符号整型以 `i` 开始，`i` 是英文单词 integer 的首字母，与之相反的是 `u`，代表无符号 unsigned 类型，有符号和无符号表示数字能否取负数。
///
/// |  长度   | 有符号类型 | 无符号类型 |
/// | ------ | ---------- | ---------- |
/// | 8 位   | i8         | u8         |
/// | 16 位  | i16        | u16        |
/// | 32 位  | i32        | u32        |
/// | 64 位  | i64        | u64        |
/// | 128 位 | i128       | u128       |
/// | arch   | isize      | usize      |
///
/// 每个有符号类型规定的数字范围是 -(2^n - 1) ~ 2^(n - 1) - 1，其中 n 是该定义形式的位长度。
/// 所以 `i8` 可存储数字范围是 -(2^7) ~ 2^7 - 1，即 -128 ~ 127。
/// 无符号类型可以存储的数字范围是 0 ~ 2^n - 1，所以 `u8` 能够存储的数字为 0 ~ 2^8 - 1，即 0 ~ 255。
/// 此外，`isize` 和 `usize` 类型取决于程序运行的计算机体系结构，在表中表示为“arch”：若使用 64 位架构系统则为 64 位，若使用 32 位架构系统则为 32 位。
/// 你可以按照上述表格所示的任意形式来编写整型的字面量。
/// 注意，可能属于多种数字类型的数字字面量允许使用类型后缀来指定类型，例如 `57u8`。
/// 数字字面量还可以使用 `_` 作为可视分隔符以方便读数，如 `1_000`，此值和 `1000` 相同。
#[test]
fn num_demo() {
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

// 类型转换
#[test]
fn number_convert_demo() {
    let decimal = 65.4321_f32;
    let integer = decimal as u8;
    let character = integer as char;

    println!("Casting: {} -> {} -> {}", decimal, integer, character);
}

// 整型不同长度、有无符号之间的转换
#[test]
fn number_convert_demo2() {
    //1.整型不同长度之间的转换
    let val_u8 = 3_u8;
    let val_u16 = val_u8 as u16;
    println!("val_u8:{},val_u16:{}", val_u8, val_u16)
}

/**
 * 数字类型demo
 */

#[test]
pub fn pow_demo() {
    let base = 2u32;
    let exponent = 8;
    let result = base.pow(exponent);
    println!("{}^{} = {}", base, exponent, result);
}

//字面量和运行符
#[test]
fn operator_demo() {
    // 短路求值的布尔逻辑
    println!("true AND false is {}", true && false);
    println!("true OR false is {}", true || false);
    println!("NOT true is {}", !true);

    // 位运算
    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);

    // 使用下划线改善数字的可读性！
    println!("One million is written as {}", 1_000_000u32);
}
/// # 整型溢出
/// | 方法          | 溢出行为                     | 返回值          | 适用场景                     |

/// |---------------|------------------------------|-----------------|------------------------------|

/// | `wrapping_*` | 二进制补码包裹（循环回绕）    | 直接返回结果值  | 密码学、循环缓冲区、哈希算法 |

/// | `checked_*`  | 返回`None`                   | `Option<T>`    | 需要明确处理错误的场景       |

/// | `overflowing_*`| 返回结果和溢出标志           | `(T, bool)`    | 需要知道是否溢出的场景       |

/// | `saturating_*`| 饱和到类型的最大或最小值      | 直接返回结果值  | 图形处理、信号处理           |
#[test]
fn overflow_test() {
    let mut value: u8 = 255;

    // 调试模式：panic
    // value += 1; // 取消注释在调试模式会 panic!

    // 发布模式：二进制补码包裹
    value = value.wrapping_add(1); // 0
    println!("包裹后的值: {}", value); // 输出 0
}

// wrapping_* - 包裹操作
#[test]
fn wrapping_test() {
    let a: u8 = 255;
    let b: u8 = 10;

    // 加法
    let wrap_add = a.wrapping_add(b); // 255 + 10 = 265 => 包裹为 9 (265 - 256 = 9)

    // 减法
    let _wrap_sub = a.wrapping_sub(10); // 255 - 10 = 245
    let wrap_sub_overflow = 0u8.wrapping_sub(1); // 0 - 1 = 255

    // 乘法
    let wrap_mul = a.wrapping_mul(2); // 255 * 2 = 510 => 254 (510 - 256 = 254)

    println!("包裹操作:");
    println!("加法: 255 + 10 = {}", wrap_add); // 9
    println!("减法: 0 - 1 = {}", wrap_sub_overflow); // 255
    println!("乘法: 255 * 2 = {}", wrap_mul); // 254
}

//checked_* - 安全检查
#[test]
fn checked_test() {
    let a: u8 = 255;
    let b: u8 = 10;

    // 加法
    let checked_add = a.checked_add(b); // Some(265) -> None

    // 减法
    let _checked_sub = a.checked_sub(10); // Some(245)
    let checked_sub_overflow = 0u8.checked_sub(1); // None

    // 乘法
    let checked_mul = a.checked_mul(2); // None

    println!("\n安全检查:");
    println!("加法: 255 + 10 = {:?}", checked_add); // None
    println!("减法: 0 - 1 = {:?}", checked_sub_overflow); // None
    println!("乘法: 255 * 2 = {:?}", checked_mul); // None
}

//overflowing_* - 溢出检测
#[test]
fn overflowing_test() {
    let a: u8 = 255;
    let b: u8 = 10;

    // 加法
    let (add_result, add_overflow) = a.overflowing_add(b); // (9, true)

    // 减法
    let (_sub_result, _sub_overflow) = a.overflowing_sub(10); // (245, false)
    let (sub_overflow_result, sub_overflow_flag) = 0u8.overflowing_sub(1); // (255, true)

    // 乘法
    let (mul_result, mul_overflow) = a.overflowing_mul(2); // (254, true)

    println!("\n溢出检测:");
    println!("加法: 255 + 10 = {} (溢出: {})", add_result, add_overflow); // 9, true
    println!(
        "减法: 0 - 1 = {} (溢出: {})",
        sub_overflow_result, sub_overflow_flag
    ); // 255, true
    println!("乘法: 255 * 2 = {} (溢出: {})", mul_result, mul_overflow); // 254, true
}

//saturating_* - 饱和运算
#[test]
fn saturating_test() {
    let a: u8 = 255;
    let b: u8 = 10;

    // 加法
    let saturating_add = a.saturating_add(b); // 255 (达到最大值)

    // 减法
    let _saturating_sub = a.saturating_sub(10); // 245
    let saturating_sub_overflow = 0u8.saturating_sub(1); // 0 (达到最小值)

    // 乘法
    let saturating_mul = a.saturating_mul(2); // 255 (达到最大值)

    println!("\n饱和运算:");
    println!("加法: 255 + 10 = {}", saturating_add); // 255
    println!("减法: 0 - 1 = {}", saturating_sub_overflow); // 0
    println!("乘法: 255 * 2 = {}", saturating_mul); // 255
}
