//! 类型转换（Conversion）
//!
//! Rust 中的类型转换是一个重要的概念。由于 Rust 是类型安全的语言，
//! 所以它不会自动进行类型转换或强制类型转换。需要显式地进行类型转换。
//! 本模块将演示几种常见的类型转换方式。

/// 1. 使用 `as` 关键字进行基本类型转换
///
/// `as` 是 Rust 中最常见和最简单的类型转换方式，
/// 用于数值类型之间的转换。
pub fn as_keyword() {
    println!("\n=== 使用 as 关键字进行类型转换 ===");
    
    let decimal = 65.4321_f32;
    
    // 显式转换为整数类型
    let integer: u8 = decimal as u8;
    println!("{} 转换为整数: {}", decimal, integer);
    
    // 显式转换为有符号整数
    let signed_integer = decimal as i32;
    println!("{} 转换为有符号整数: {}", decimal, signed_integer);
    
    // 当转换可能导致数据丢失时，Rust 会进行截断或环绕
    let large_number = 1000_i16;
    let small_number = large_number as i8; // i8 范围是 -128 到 127
    println!("{} 转换为 i8: {}", large_number, small_number);
    
    // 字符和数字之间的转换
    let character = 'A' as u8;
    println!("字符 'A' 的 ASCII 值: {}", character);
    
    let number = 66_u8;
    let char_from_number = number as char;
    println!("数字 {} 对应的字符: {}", number, char_from_number);
}

/// 2. 使用类型转换特性（From 和 Into）
///
/// `From` 和 `Into` 特性是 Rust 中更安全和更常用的类型转换方式。
/// 如果一个类型实现了 `From` 特性，那么它自动获得对应的 `Into` 特性。
pub fn from_into_traits() {
    println!("\n=== 使用 From 和 Into 特性进行类型转换 ===");
    
    // String::from 和 Into<String>
    let my_str = "hello";
    let string1 = String::from(my_str);
    let string2: String = my_str.into();
    
    println!("从 &str 转换为 String: '{}' 和 '{}'", string1, string2);
    
    // 数值类型之间的安全转换
    let num_i32: i32 = 5;
    let num_i64: i64 = num_i32.into(); // i32 可以安全地转换为 i64
    println!("i32 {} 转换为 i64: {}", num_i32, num_i64);
    
    // 自定义类型转换示例
    #[derive(Debug, Clone)]
    struct MyInt(i32);
    
    #[derive(Debug)]
    struct YourInt(i32);
    
    // 实现 From 特性，允许从 MyInt 转换为 YourInt
    impl From<MyInt> for YourInt {
        fn from(item: MyInt) -> Self {
            YourInt(item.0)
        }
    }
    
    let my_int = MyInt(42);
    let your_int: YourInt = my_int.clone().into();
    println!("自定义类型转换: {:?} -> {:?}", my_int, your_int);
}

/// 3. 使用 TryFrom 和 TryInto 进行可能失败的转换
///
/// 当转换可能失败时，应该使用 `TryFrom` 和 `TryInto` 特性，
/// 它们返回 `Result` 类型而不是直接返回值。
pub fn try_from_into_traits() {
    println!("\n=== 使用 TryFrom 和 TryInto 进行可能失败的转换 ===");
    
    use std::convert::TryFrom;
    use std::convert::TryInto;
    
    // 尝试将大数转换为小数类型
    let big_number = 1000i32;
    let small_number = i8::try_from(big_number);
    
    match small_number {
        Ok(value) => println!("成功转换: {}", value),
        Err(e) => println!("转换失败: {}", e),
    }
    
    // 在范围内转换
    let small_number = 50i32;
    let converted: Result<i8, _> = small_number.try_into();
    
    match converted {
        Ok(value) => println!("成功转换: {}", value),
        Err(e) => println!("转换失败: {}", e),
    }
}

/// 4. 解析字符串为数值类型
///
/// 字符串到数值的转换是一种常见的操作，通常使用 `parse` 方法。
pub fn parsing_strings() {
    println!("\n=== 解析字符串为数值类型 ===");
    
    let parsed: i32 = "5".parse().unwrap();
    println!("字符串 '5' 解析为 i32: {}", parsed);
    
    let parsed_float: f64 = "3.14159".parse().unwrap();
    println!("字符串 '3.14159' 解析为 f64: {}", parsed_float);
    
    // 错误处理示例
    let invalid_parse = "abc".parse::<i32>();
    match invalid_parse {
        Ok(value) => println!("解析成功: {}", value),
        Err(e) => println!("解析失败: {:?}", e),
    }
    
    // 使用 turbofish 语法 (::<>)
    let another_parse = "123".parse::<i32>().unwrap();
    println!("使用 turbofish 语法解析: {}", another_parse);
}

/// 5. 使用指针转换
///
/// 在处理原始指针和引用时，需要进行指针类型之间的转换。
pub fn pointer_conversion() {
    println!("\n=== 指针转换示例 ===");
    
    let array = [1, 2, 3];
    let ptr = array.as_ptr();
    
    // 将指针转换为 usize
    let address = ptr as usize;
    println!("数组首元素的地址: 0x{:x}", address);
    
    // 从 usize 转换回指针（不安全操作）
    let _ptr_back = address as *const i32;
    
    // 引用到原始指针的转换
    let x = 42;
    let raw_ptr = &x as *const i32;
    println!("变量 x 的地址: {:p}", raw_ptr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_as_keyword() {
        let decimal = 65.4321_f32;
        let integer: u8 = decimal as u8;
        assert_eq!(integer, 65);
        
        let large_number = 1000_i16;
        let small_number = large_number as i8;
        assert_eq!(small_number, -24); // 由于环绕，1000 超出了 i8 的范围
    }

    #[test]
    fn test_from_into_traits() {
        let my_str = "hello";
        let string1 = String::from(my_str);
        let string2: String = my_str.into();
        assert_eq!(string1, "hello");
        assert_eq!(string2, "hello");
        
        // 测试自定义类型的转换
        #[derive(Debug, Clone, PartialEq)]
        struct MyInt(i32);
        
        #[derive(Debug, PartialEq)]
        struct YourInt(i32);
        
        impl From<MyInt> for YourInt {
            fn from(item: MyInt) -> Self {
                YourInt(item.0)
            }
        }
        
        let my_int = MyInt(42);
        let your_int: YourInt = my_int.clone().into();
        assert_eq!(your_int, YourInt(42));
    }

    #[test]
    fn test_try_from_into_traits() {
        use std::convert::TryFrom;
        
        // 测试超出范围的转换应该失败
        let big_number = 1000i32;
        let small_number = i8::try_from(big_number);
        assert!(small_number.is_err());
        
        // 测试在范围内的转换应该成功
        let small_number = 50i32;
        let converted: Result<i8, _> = small_number.try_into();
        assert!(converted.is_ok());
        assert_eq!(converted.unwrap(), 50);
    }

    #[test]
    fn test_parsing_strings() {
        let parsed: i32 = "5".parse().unwrap();
        assert_eq!(parsed, 5);
        
        let parsed_float: f64 = "3.14159".parse().unwrap();
        assert_eq!(parsed_float, 3.14159);
        
        // 测试无效解析应该失败
        let invalid_parse = "abc".parse::<i32>();
        assert!(invalid_parse.is_err());
    }
}