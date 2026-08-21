//! 并发模块
//!
//! 包含Rust中的并发编程特性，如：
//! - 线程
//! - 消息传递
//! - 共享状态
//! - Send和Sync特征
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | threads | 线程 | spawn、join、move闭包 |
//! | message_passing | 消息传递 | channel、mpsc |
//! | shared_state | 共享状态 | Mutex、Arc |
//! | send_sync | Send和Sync | 自动实现、手动实现 |

pub mod message_passing;
pub mod send_sync;
pub mod shared_state;
pub mod threads;
