//! Result 枚举示例
//!
//! Result<T, E> 枚举用于处理可能失败的操作，它有两个变体：
//! - Ok(T): 表示操作成功，包含结果值
//! - Err(E): 表示操作失败，包含错误信息

/// Result 基础用法
pub fn result_basics() {
    // 定义可能失败的函数
    fn divide(dividend: f64, divisor: f64) -> Result<f64, String> {
        if divisor == 0.0 { Err(String::from("除数不能为零")) } else { Ok(dividend / divisor) }
    }

    // 使用 Result
    let result1 = divide(10.0, 2.0);
    let result2 = divide(10.0, 0.0);

    println!("Result 基础示例:");
    println!("10 / 2 = {:?}", result1);
    println!("10 / 0 = {:?}", result2);
}

/// 处理 Result 值
pub fn handling_result() {
    fn divide(dividend: f64, divisor: f64) -> Result<f64, String> {
        if divisor == 0.0 { Err(String::from("除数不能为零")) } else { Ok(dividend / divisor) }
    }

    let result = divide(10.0, 2.0);

    // 使用 match 处理 Result
    match result {
        Ok(value) => println!("结果是: {}", value),
        Err(e) => println!("错误: {}", e),
    }

    // 使用 if let 简化处理
    if let Ok(value) = divide(20.0, 4.0) {
        println!("20 / 4 = {}", value);
    }
}

/// Result 的常用方法
pub fn result_methods() {
    fn divide(dividend: f64, divisor: f64) -> Result<f64, String> {
        if divisor == 0.0 { Err(String::from("除数不能为零")) } else { Ok(dividend / divisor) }
    }

    let success_result: Result<i32, &str> = Ok(10);
    let error_result: Result<i32, &str> = Err("出错了");

    println!("Result 方法示例:");

    // 使用 is_ok 和 is_err
    println!("success_result is ok: {}", success_result.is_ok());
    println!("error_result is err: {}", error_result.is_err());

    // 使用 unwrap 和 expect
    println!("success_result unwrap: {}", success_result.unwrap());
    println!("success_result expect: {}", success_result.expect("操作失败"));

    // 使用 unwrap_or 提供默认值
    println!("error_result unwrap_or: {}", error_result.unwrap_or(0));

    // 使用 map 转换成功值
    let mapped = success_result.map(|x| x * 2);
    println!("success_result map: {:?}", mapped);

    // 使用 map_err 转换错误值
    let mapped_err = error_result.map_err(|e| format!("错误: {}", e));
    println!("error_result map_err: {:?}", mapped_err);
}

/// 传播错误
pub fn propagating_errors() -> Result<String, String> {
    fn divide(dividend: f64, divisor: f64) -> Result<f64, String> {
        if divisor == 0.0 { Err(String::from("除数不能为零")) } else { Ok(dividend / divisor) }
    }

    // 使用 ? 操作符传播错误
    let result = divide(10.0, 2.0)?; // 如果出错，立即返回 Err
    Ok(format!("结果是: {}", result))
}

/// 使用 ? 操作符简化错误处理
pub fn using_question_mark() {
    fn divide(dividend: f64, divisor: f64) -> Result<f64, String> {
        if divisor == 0.0 { Err(String::from("除数不能为零")) } else { Ok(dividend / divisor) }
    }

    fn calculate() -> Result<f64, String> {
        let a = divide(10.0, 2.0)?; // 5.0
        let b = divide(a, 2.0)?; // 2.5
        Ok(b)
    }

    match calculate() {
        Ok(result) => println!("计算结果: {}", result),
        Err(e) => println!("计算错误: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_result_basics() {
        result_basics();
    }

    #[test]
    fn test_handling_result() {
        handling_result();
    }

    #[test]
    fn test_result_methods() {
        result_methods();
    }

    #[test]
    fn test_propagating_errors() {
        let result = propagating_errors();
        assert!(result.is_ok());
    }

    #[test]
    fn test_using_question_mark() {
        using_question_mark();
    }
}
