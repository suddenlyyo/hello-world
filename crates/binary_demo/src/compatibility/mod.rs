//! 兼容性模块
//! 
//! 包含Rust中的兼容性相关概念，如：
//! - 版本兼容性
//! - 条件编译
//! - 元编程
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | compatibility | 版本兼容性 | 稳定性保证、API演进 |
//! | meta | 元编程 | 属性、配置、文档 |
//!
//! ## 使用示例
//!
//! ```rust
//! // 条件编译示例
//! #[cfg(target_os = "linux")]
//! fn are_you_on_linux() {
//!     println!("你在Linux系统上运行!");
//! }
//!
//! #[cfg(not(target_os = "linux"))]
//! fn are_you_on_linux() {
//!     println!("你不在Linux系统上运行!");
//! }
//!
//! // 版本和特性检查
//! #[cfg(feature = "advanced")]
//! fn advanced_feature() {
//!     // 高级特性实现
//! }
//!
//! // 文档示例
//! /// 这是一个函数示例
//! ///
//! /// # Examples
//! ///
//! /// ```
//! /// let result = 2 + 2;
//! /// assert_eq!(result, 4);
//! /// ```
//! fn example_function() -> i32 {
//!     42
//! }
//! ```

pub mod compatibility;
pub mod meta;