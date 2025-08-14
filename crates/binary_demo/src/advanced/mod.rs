//! 高级特性模块
//!
//! 包含Rust中的高级编程概念，如：
//! - 闭包和迭代器
//! - 声明宏
//! - 生命周期
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | closures | 闭包 | 匿名函数、捕获环境 |
//! | declarative_macros | 声明宏 | macro_rules!、代码生成 |
//! | lifetimes | 生命周期 | 生命周期注解、借用检查 |

pub mod closures;
pub mod declarative_macros;
pub mod lifetimes;