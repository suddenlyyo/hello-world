//! 数据结构模块
//!
//! 包含Rust中常用的数据结构类型，如：
//! - 结构体
//! - 向量(Vector)
//! - 字符串
//! - 哈希映射和集合
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | struct | 结构体 | 单元结构体、元组结构体、具名字段结构体 |
//! | vec | 向量 | 动态数组、可增长 |
//! | string | 字符串 | String、&str |
//! | hash_map | 哈希映射 | 键值对存储 |
//! | hash_set | 哈希集合 | 唯一值存储 |
//! | std_types | 标准类型 | Box、Rc、Cell、RefCell |

pub mod r#struct;
pub mod vec;
pub mod string;
pub mod hash_map;
pub mod hash_set;
pub mod std_types;