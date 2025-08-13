//! 模式匹配示例
//!
//! match 允许我们将一个值与一系列模式进行比较并执行相应的代码

/// 基础模式匹配
///
/// match 类似于其他语言中的 switch 语句，但功能更强大
#[allow(dead_code)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

pub fn match_basics() {
    fn value_in_cents(coin: Coin) -> u8 {
        match coin {
            Coin::Penny => {
                println!("幸运 penny!");
                1
            },
            Coin::Nickel => 5,
            Coin::Dime => 10,
            Coin::Quarter => 25,
        }
    }

    let coin_value = value_in_cents(Coin::Dime);
    println!("Dime 的价值: {} 分", coin_value);
}

/// 匹配 Option<T> 类型
///
/// match 对 Option<T> 类型特别有用
pub fn matching_option() {
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    println!("匹配 Option 示例:");
    println!("5 + 1 = {:?}", six);
    println!("None + 1 = {:?}", none);
}

/// 使用 _ 通配符
///
/// _ 模式会匹配所有可能的值
pub fn wildcard_pattern() {
    let some_u8_value = 0u8;

    match some_u8_value {
        1 => println!("一"),
        3 => println!("三"),
        5 => println!("五"),
        7 => println!("七"),
        _ => println!("其他值"), // _ 会匹配所有其他情况
    }
}

/// if let 简洁控制流
///
/// if let 语法让我们只关心一种匹配模式，而忽略其他所有模式
pub fn if_let_control() {
    let some_u8_value = Some(0u8);

    // 使用 match
    match some_u8_value {
        Some(3) => println!("匹配到了三"),
        _ => (), // 忽略其他所有情况
    }

    // 使用 if let 简化代码
    if let Some(3) = some_u8_value {
        println!("匹配到了三");
    }

    // if let 也可以包含 else
    let another_u8_value = Some(5u8);
    if let Some(3) = another_u8_value {
        println!("匹配到了三");
    } else {
        println!("没有匹配到三");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_basics() {
        match_basics();
    }

    #[test]
    fn test_matching_option() {
        matching_option();
    }

    #[test]
    fn test_wildcard_pattern() {
        wildcard_pattern();
    }

    #[test]
    fn test_if_let_control() {
        if_let_control();
    }
}
