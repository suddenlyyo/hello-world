//! 并发编程示例
//!
//! 本模块展示了Rust中的并发编程概念，包括：
//! - 线程创建和管理
//! - 消息传递（通道）
//! - 共享状态并发
//! - Sync和Send trait
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | threads | 线程 | thread::spawn, JoinHandle, move闭包 |
//! | message_passing | 消息传递 | mpsc通道, Sender, Receiver |
//! | shared_state | 共享状态 | Mutex, Arc, 原子操作 |
//! | send_sync | Send和Sync trait | 线程安全, 自动实现, 手动实现 |

/// 线程示例
pub mod threads;

/// 消息传递示例
pub mod message_passing;

/// 共享状态示例
pub mod shared_state;

/// Send和Sync trait示例
pub mod send_sync;