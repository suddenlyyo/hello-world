//! 线程创建和管理示例
//!
//! 展示如何在Rust中创建和管理线程

use std::thread;
use std::time::Duration;

/// 创建一个简单的线程
pub fn create_thread() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();
}

/// 使用move关键字将所有权转移到线程中
pub fn move_closure() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {:?}", v);
    });

    handle.join().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_creation() {
        // 注意：这个测试不会验证输出，只是确保代码能正常运行
        create_thread();
    }

    #[test]
    fn test_move_closure() {
        move_closure();
    }
}
