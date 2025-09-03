//! 兼容性模块
//!
//! 包含Rust中与兼容性相关的内容，如：
//! - 版本兼容性
//! - 条件编译
//! - 元信息
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | compatibility | 兼容性 | cfg属性、版本控制 |
//! | meta | 元信息 | 文件头、文档注释 |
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

