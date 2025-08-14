//! Send和Sync trait示例
//!
//! 展示Rust中自动实现的Send和Sync trait

use std::sync::{Arc, Mutex};
use std::thread;

/// 展示Send trait的使用
/// Send trait表示一个类型的所有权可以在线程间传递
pub fn send_trait_example() {
    let value = String::from("hello");

    // String类型实现了Send trait，所以可以在线程间移动
    let handle = thread::spawn(move || {
        println!("Value in thread: {}", value);
    });

    handle.join().unwrap();
}

/// 展示Sync trait的使用
/// Sync trait表示一个类型可以安全地在多个线程间共享引用
pub fn sync_trait_example() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    // Arc<T>类型实现了Sync trait，所以可以在多个线程间共享
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Counter value: {}", *counter.lock().unwrap());
}

/// 展示手动实现Send和Sync的注意事项
/// 注意：通常不需要手动实现Send和Sync，应让Rust自动实现
/// 这里仅用于演示目的
pub fn manual_send_sync() {
    // 大多数类型都自动实现了Send和Sync
    // 例如：
    // - 基本类型 (i32, bool, char等)
    // - 包含Send/Sync类型的复合类型 (Vec<T>, Box<T>, Option<T>等)
    // - 引用类型 (&T) 当T: Sync时

    let x = 5;
    let y = String::from("hello");
    let z = vec![1, 2, 3];

    // 这些类型都是Send和Sync的
    let handle = thread::spawn(move || {
        println!("x: {}, y: {}, z: {:?}", x, y, z);
    });

    handle.join().unwrap();
}

/// 展示不满足Send/Sync约束的情况
pub fn non_send_sync_example() {
    // Rc<T>类型不是Send的，因为它使用非线程安全的引用计数
    // 下面的代码会编译失败:
    /*
    let rc = std::rc::Rc::new(5);
    let handle = thread::spawn(move || {
        println!("{:?}", rc);
    });
    */

    // 为了解决这个问题，应该使用Arc<T>（原子引用计数）
    let arc = Arc::new(5);
    let handle = thread::spawn(move || {
        println!("{:?}", arc);
    });

    handle.join().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_send_trait() {
        send_trait_example();
    }

    #[test]
    fn test_sync_trait() {
        sync_trait_example();
    }

    #[test]
    fn test_manual_send_sync() {
        manual_send_sync();
    }

    #[test]
    fn test_non_send_sync() {
        non_send_sync_example();
    }
}
