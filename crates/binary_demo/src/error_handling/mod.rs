//! 错误处理模块
//!
//! 包含Rust中的错误处理机制，如：
//! - panic! 宏
//! - Result 枚举
//! - Option 枚举
//! - ? 操作符
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | panic | 不可恢复错误 | panic!宏 |
//! | result | 可恢复错误 | Result枚举、?操作符 |
//! | option | 可选值 | Option枚举、Some、None |
//!
//! ## 使用示例
//!
//! ```rust
//! // Option 使用示例
//! let some_number = Some(5);
//! let absent_number: Option<i32> = None;
//!
//! match some_number {
//!     Some(n) => println!("数字是: {}", n),
//!     None => println!("没有数字"),
//! }
//!
//! // Result 使用示例
//! fn divide(dividend: f64, divisor: f64) -> Result<f64, &'static str> {
//!     if divisor == 0.0 {
//!         Err("除数不能为零")
//!     } else {
//!         Ok(dividend / divisor)
//!     }
//! }
//!
//! match divide(10.0, 2.0) {
//!     Ok(result) => println!("结果: {}", result),
//!     Err(e) => println!("错误: {}", e),
//! }
//!
//! // 使用 ? 操作符简化错误处理
//! fn read_file_content() -> Result<String, std::io::Error> {
//!     use std::fs;
//!     let content = fs::read_to_string("test.txt")?;
//!     Ok(content)
//! }
//! ```

pub mod panic;
pub mod result;
pub mod option;