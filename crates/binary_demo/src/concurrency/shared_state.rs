//! 共享状态并发示例
//!
//! 展示如何在多个线程间安全地共享状态

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// 使用Mutex在多个线程间共享可变数据
pub fn mutex_example() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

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

    println!("Result: {}", *counter.lock().unwrap());
}

/// 展示死锁的可能性
pub fn deadlock_example() {
    let mutex1 = Arc::new(Mutex::new(1));
    let mutex2 = Arc::new(Mutex::new(2));
    let mutex1_clone = Arc::clone(&mutex1);
    let mutex2_clone = Arc::clone(&mutex2);

    // 注意：这个示例可能会导致死锁，仅用于演示目的
    // 在实际代码中应该避免这样的模式
    let handle1 = thread::spawn(move || {
        let _lock1 = mutex1.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _lock2 = mutex2.lock().unwrap();
        println!("Thread 1 acquired both locks");
    });

    let handle2 = thread::spawn(move || {
        let _lock2 = mutex2_clone.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _lock1 = mutex1_clone.lock().unwrap();
        println!("Thread 2 acquired both locks");
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutex() {
        mutex_example();
    }

    #[test]
    #[ignore] // 忽略这个测试，因为它可能导致死锁
    fn test_deadlock() {
        deadlock_example();
    }
}
