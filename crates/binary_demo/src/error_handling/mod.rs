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

pub mod panic;
pub mod result;
pub mod option;